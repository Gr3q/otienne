<?php
declare(strict_types=1);

namespace CalmColumnFreshRssBackend;

final class Sync {
	public const TOKEN_RETENTION_SECONDS = 604_800;
	public const SESSION_RETENTION_SECONDS = 3_600;
	private const ALL_TYPES = ['subscriptions', 'content', 'state'];
	private const FEED_ENTRY_TYPE = 'a';

	/** @param list<string> $types */
	public static function changes(string $username, ?string $since, array $types, ?string $cursor, int $limit): array {
		self::pruneStale($username);
		if ($cursor !== null) {
			return self::continueSession($username, $cursor);
		}
		if ($since === null) {
			$bounds = self::currentBounds();
			$subscriptions = self::currentSubscriptions($username);
			self::saveSubscriptionsSnapshot($username, $subscriptions['hashes']);
			$token = self::createToken($username, [
				'entryId' => $bounds['entryId'],
				'lastModified' => $bounds['lastModified'],
				'lastUserModified' => $bounds['lastUserModified'],
				'subscriptions' => $subscriptions['hash'],
			]);
			return ['changes' => self::emptyChanges($types), 'nextToken' => $token];
		}
		$baseline = self::loadToken($username, $since);
		return self::startSession($username, $since, $baseline, $types, $limit);
	}

	private static function startSession(string $username, string $since, array $baseline, array $types, int $limit): array {
		self::refreshSubscriptionSnapshot($username, $baseline['subscriptions']);
		$bounds = self::currentBounds();
		$currentSubscriptions = null;
		$subsDiff = ['added' => [], 'updated' => [], 'removed' => []];
		if (in_array('subscriptions', $types, true)) {
			$currentSubscriptions = self::currentSubscriptions($username);
			$baselineHashes = self::loadSubscriptionsSnapshot($username, $baseline['subscriptions']);
			if ($baselineHashes === null) {
				throw new Problem('syncTokenExpired');
			}
			$subsDiff = self::subscriptionDiff($baselineHashes, $currentSubscriptions);
			self::saveSubscriptionsSnapshot($username, $currentSubscriptions['hashes']);
		}
		$newBaseline = [
			'entryId' => in_array('content', $types, true) ? $bounds['entryId'] : $baseline['entryId'],
			'lastModified' => in_array('content', $types, true) ? $bounds['lastModified'] : $baseline['lastModified'],
			'lastUserModified' => in_array('state', $types, true) ? $bounds['lastUserModified'] : $baseline['lastUserModified'],
			'subscriptions' => $currentSubscriptions === null ? $baseline['subscriptions'] : $currentSubscriptions['hash'],
		];
		$sessionId = Storage::randomId(24);
		$session = [
			'created' => time(),
			'since' => $since,
			'types' => $types,
			'limit' => $limit,
			'baseline' => $baseline,
			'target' => [
				'entryId' => $bounds['entryId'],
				'lastModified' => $bounds['lastModified'],
				'lastUserModified' => $bounds['lastUserModified'],
				'subscriptions' => $currentSubscriptions['hash'] ?? $baseline['subscriptions'],
			],
			'newBaseline' => $newBaseline,
			'subsDiff' => $subsDiff,
		];
		self::writeSession($username, $sessionId, $session);
		$progress = [
			'subs' => ['added' => 0, 'updated' => 0, 'removed' => 0],
			'contentAdded' => ['afterId' => $baseline['entryId'], 'done' => false],
			'contentUpdated' => ['scanned' => null, 'done' => false],
			'state' => ['scanned' => null, 'done' => false],
		];
		return self::processSession($username, $sessionId, $session, $progress);
	}

	private static function continueSession(string $username, string $cursor): array {
		if (preg_match('/^dc_[0-9a-f]{40}$/D', $cursor) !== 1) {
			throw new Problem('validationFailed');
		}
		$checkpoint = Storage::readJson(self::checkpointPath($username, $cursor));
		$sessionId = $checkpoint['sessionId'] ?? null;
		$progress = $checkpoint['progress'] ?? null;
		if (!is_string($sessionId)
			|| !Storage::validToken($sessionId, 16, 128)
			|| !self::validProgress($progress)) {
			throw new Problem('syncTokenExpired');
		}
		$session = self::loadSession($username, $sessionId);
		return self::processSession($username, $sessionId, $session, $progress);
	}

	private static function loadSession(string $username, string $sessionId): array {
		$session = Storage::readJson(self::sessionPath($username, $sessionId));
		if ($session === null
			|| !is_int($session['created'] ?? null)
			|| $session['created'] <= time() - self::SESSION_RETENTION_SECONDS
			|| !is_array($session['types'] ?? null)
			|| !is_int($session['limit'] ?? null)
			|| !is_array($session['baseline'] ?? null)
			|| !is_array($session['target'] ?? null)
			|| !is_array($session['newBaseline'] ?? null)
			|| !is_array($session['subsDiff'] ?? null)) {
			throw new Problem('syncTokenExpired');
		}
		foreach (['subscriptions', 'subsDiff'] as $key) {
			if (!self::validProgressKey($session, $key)) {
				throw new Problem('syncTokenExpired');
			}
		}
		foreach ($session['types'] as $type) {
			if (!is_string($type) || !in_array($type, self::ALL_TYPES, true)) {
				throw new Problem('syncTokenExpired');
			}
		}
		if (!is_string($session['baseline']['entryId'] ?? null)
			|| !is_string($session['target']['entryId'] ?? null)
			|| !is_string($session['newBaseline']['entryId'] ?? null)) {
			throw new Problem('syncTokenExpired');
		}
		return $session;
	}

	private static function validProgressKey(array $session, string $key): bool {
		if ($key === 'subscriptions') {
			return is_string($session['baseline']['subscriptions'] ?? null)
				&& is_string($session['newBaseline']['subscriptions'] ?? null)
				&& is_string($session['target']['subscriptions'] ?? null);
		}
		$diff = $session['subsDiff'];
		return is_array($diff['added'] ?? null)
			&& is_array($diff['updated'] ?? null)
			&& is_array($diff['removed'] ?? null);
	}

	private static function validProgress(mixed $progress): bool {
		if (!is_array($progress)) {
			return false;
		}
		$subs = $progress['subs'] ?? null;
		$added = $progress['contentAdded'] ?? null;
		$updated = $progress['contentUpdated'] ?? null;
		$state = $progress['state'] ?? null;
		return is_array($subs)
			&& is_int($subs['added'] ?? null)
			&& is_int($subs['updated'] ?? null)
			&& is_int($subs['removed'] ?? null)
			&& is_array($added)
			&& is_string($added['afterId'] ?? null)
			&& is_bool($added['done'] ?? null)
			&& is_array($updated)
			&& self::validPair($updated['scanned'] ?? null)
			&& is_bool($updated['done'] ?? null)
			&& is_array($state)
			&& self::validPair($state['scanned'] ?? null)
			&& is_bool($state['done'] ?? null);
	}

	private static function processSession(string $username, string $sessionId, array $session, array $progress): array {
		$session['progress'] = $progress;
		$types = $session['types'];
		$remaining = $session['limit'];
		$changes = self::emptyChanges($types);
		if (in_array('subscriptions', $types, true) && $remaining > 0) {
			self::fillSubscriptions($session, $changes['subscriptions'], $remaining);
		}
		if (in_array('content', $types, true) && $remaining > 0) {
			self::fillContentAdded($username, $session, $changes['content'], $remaining);
			if ($remaining > 0) {
				self::fillContentUpdated($username, $session, $changes['content'], $remaining);
			}
		}
		if (in_array('state', $types, true) && $remaining > 0) {
			self::fillState($username, $session, $changes['state'], $remaining);
		}
		$done = self::isDone($session);
		if (!$done) {
			$cursor = self::saveCheckpoint($username, $sessionId, $session['progress']);
			return ['changes' => $changes, 'links' => ['next' => '?cursor=' . rawurlencode($cursor)]];
		}
		$newBaseline = $session['newBaseline'];
		if (!self::subscriptionSnapshotExists($username, $newBaseline['subscriptions'])) {
			throw new Problem('syncTokenExpired');
		}
		return ['changes' => $changes, 'nextToken' => self::createSessionToken($username, $sessionId, $newBaseline)];
	}

	private static function fillSubscriptions(array &$session, array &$changes, int &$remaining): void {
		$progress = &$session['progress']['subs'];
		foreach (['added', 'updated', 'removed'] as $category) {
			$items = $session['subsDiff'][$category];
			while ($progress[$category] < count($items) && $remaining > 0) {
				$changes[$category][] = $items[$progress[$category]];
				$progress[$category]++;
				$remaining--;
			}
		}
	}

	private static function fillContentAdded(string $username, array &$session, array &$changes, int &$remaining): void {
		$progress = &$session['progress']['contentAdded'];
		if ($progress['done']) {
			return;
		}
		$targetId = $session['target']['entryId'];
		$needed = $remaining;
		$minId = self::incrementId($progress['afterId']);
		$entries = self::fetchEntries(
			type: self::FEED_ENTRY_TYPE,
			sort: 'id',
			order: 'ASC',
			id_min: $minId,
			limit: $needed + 1,
		);
		if ($entries === []) {
			$progress['done'] = true;
			return;
		}
		$emitted = 0;
		$sawBeyondTarget = false;
		foreach ($entries as $entry) {
			$id = $entry->id();
			if (Ids::compareIds($id, $targetId) > 0) {
				$sawBeyondTarget = true;
				break;
			}
			if ($emitted >= $needed) {
				break;
			}
			$changes['added'][] = Api::articleItem($username, $entry);
			$progress['afterId'] = $id;
			$emitted++;
			$remaining--;
		}
		if ($sawBeyondTarget) {
			$progress['done'] = true;
		} elseif ($emitted < $needed && count($entries) < $needed + 1) {
			$progress['done'] = true;
		}
	}

	private static function fillContentUpdated(string $username, array &$session, array &$changes, int &$remaining): void {
		$progress = &$session['progress']['contentUpdated'];
		if ($progress['done']) {
			return;
		}
		$target = $session['target']['lastModified'];
		if ($target === null) {
			$progress['done'] = true;
			return;
		}
		$baseline = $session['baseline']['lastModified'];
		if ($baseline !== null && self::comparePairs($target, $baseline) <= 0) {
			$progress['done'] = true;
			return;
		}
		$baselineEntryId = $session['baseline']['entryId'];
		while ($remaining > 0 && !$progress['done']) {
			$batch = max(25, $remaining);
			$scanned = $progress['scanned'];
			$entries = self::fetchScannedEntries('lastModified', $scanned, $batch);
			if ($entries === []) {
				$progress['done'] = true;
				break;
			}
			$filled = false;
			foreach ($entries as $entry) {
				$pair = ['value' => $entry->lastModified() ?? 0, 'id' => $entry->id()];
				$progress['scanned'] = $pair;
				if (self::comparePairs($pair, $target) > 0) {
					continue;
				}
				if ($baseline !== null && self::comparePairs($pair, $baseline) <= 0) {
					$progress['done'] = true;
					break;
				}
				if (Ids::compareIds($entry->id(), $baselineEntryId) > 0) {
					continue;
				}
				$changes['updated'][] = Api::articleItem($username, $entry);
				$remaining--;
				if ($remaining === 0) {
					$filled = true;
					break;
				}
			}
			if (!$progress['done'] && !$filled && count($entries) < $batch) {
				$progress['done'] = true;
			}
		}
	}

	private static function fillState(string $username, array &$session, array &$changes, int &$remaining): void {
		$progress = &$session['progress']['state'];
		if ($progress['done']) {
			return;
		}
		$target = $session['target']['lastUserModified'];
		if ($target === null) {
			$progress['done'] = true;
			return;
		}
		$baseline = $session['baseline']['lastUserModified'];
		if ($baseline !== null && self::comparePairs($target, $baseline) <= 0) {
			$progress['done'] = true;
			return;
		}
		while ($remaining > 0 && !$progress['done']) {
			$batch = max(25, $remaining);
			$scanned = $progress['scanned'];
			$entries = self::fetchScannedEntries('lastUserModified', $scanned, $batch);
			if ($entries === []) {
				$progress['done'] = true;
				break;
			}
			$filled = false;
			foreach ($entries as $entry) {
				$pair = ['value' => $entry->lastUserModified() ?? 0, 'id' => $entry->id()];
				$progress['scanned'] = $pair;
				if (self::comparePairs($pair, $target) > 0) {
					continue;
				}
				if ($baseline !== null && self::comparePairs($pair, $baseline) <= 0) {
					$progress['done'] = true;
					break;
				}
				$changes[] = ['articleId' => Ids::articleId($username, $entry->id()), 'state' => Api::stateItem($entry)];
				$remaining--;
				if ($remaining === 0) {
					$filled = true;
					break;
				}
			}
			if (!$progress['done'] && !$filled && count($entries) < $batch) {
				$progress['done'] = true;
			}
		}
	}

	private static function isDone(array $session): bool {
		$types = $session['types'];
		if (in_array('subscriptions', $types, true)) {
			$progress = $session['progress']['subs'];
			foreach (['added', 'updated', 'removed'] as $category) {
				if ($progress[$category] < count($session['subsDiff'][$category])) {
					return false;
				}
			}
		}
		if (in_array('content', $types, true)
			&& (!$session['progress']['contentAdded']['done'] || !$session['progress']['contentUpdated']['done'])) {
			return false;
		}
		if (in_array('state', $types, true) && !$session['progress']['state']['done']) {
			return false;
		}
		return true;
	}

	private static function currentBounds(): array {
		$topId = self::fetchEntries(type: self::FEED_ENTRY_TYPE, sort: 'id', order: 'DESC', limit: 1);
		$topModified = self::fetchEntries(type: self::FEED_ENTRY_TYPE, sort: 'lastModified', order: 'DESC', limit: 1);
		$topUserModified = self::fetchEntries(type: self::FEED_ENTRY_TYPE, sort: 'lastUserModified', order: 'DESC', limit: 1);
		$entry = $topId[0] ?? null;
		$modified = $topModified[0] ?? null;
		$userModified = $topUserModified[0] ?? null;
		return [
			'entryId' => $entry === null ? '0' : $entry->id(),
			'lastModified' => $modified === null ? null : ['value' => $modified->lastModified() ?? 0, 'id' => $modified->id()],
			'lastUserModified' => $userModified === null ? null : ['value' => $userModified->lastUserModified() ?? 0, 'id' => $userModified->id()],
		];
	}

	private static function fetchScannedEntries(string $sort, ?array $scanned, int $limit): array {
		$entries = self::fetchEntries(
			type: self::FEED_ENTRY_TYPE,
			sort: $sort,
			order: 'DESC',
			continuation_id: $scanned === null ? '0' : $scanned['id'],
			continuation_values: $scanned === null ? [] : [$scanned['value']],
			limit: $scanned === null ? $limit : $limit + 1,
		);
		if ($scanned === null) {
			return $entries;
		}
		return array_values(array_filter(
			$entries,
			static function (\FreshRSS_Entry $entry) use ($sort, $scanned): bool {
				$value = $sort === 'lastModified'
					? $entry->lastModified() ?? 0
					: $entry->lastUserModified() ?? 0;
				return self::comparePairs(['value' => $value, 'id' => $entry->id()], $scanned) < 0;
			},
		));
	}

	/** @return list<\FreshRSS_Entry> */
	private static function fetchEntries(
		string $type = self::FEED_ENTRY_TYPE,
		int $id = 0,
		int $state = \FreshRSS_Entry::STATE_ALL,
		string $sort = 'id',
		string $order = 'DESC',
		string $id_min = '0',
		string $continuation_id = '0',
		array $continuation_values = [],
		int $limit = 1,
	): array {
		$dao = \FreshRSS_Factory::createEntryDao();
		$entries = [];
		foreach ($dao->listWhere(
			type: $type,
			id: $id,
			state: $state,
			sort: $sort,
			order: $order,
			id_min: $id_min,
			continuation_id: $continuation_id,
			continuation_values: $continuation_values,
			limit: $limit,
			secondary_sort: 'id',
			secondary_sort_order: 'DESC',
		) as $entry) {
			$entries[] = $entry;
		}
		return $entries;
	}

	private static function currentSubscriptions(string $username): array {
		$items = [];
		$hashes = [];
		foreach (\FreshRSS_Factory::createFeedDao()->listFeeds() as $feed) {
			$item = Api::sourceItem($username, $feed);
			$sourceId = $item['sourceId'];
			$items[$sourceId] = $item;
			$hashes[$sourceId] = hash('sha256', json_encode($item, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR));
		}
		ksort($hashes);
		ksort($items);
		return [
			'items' => $items,
			'hashes' => $hashes,
			'hash' => hash('sha256', json_encode($hashes, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR)),
		];
	}

	private static function subscriptionDiff(array $baseline, array $current): array {
		$added = [];
		$updated = [];
		$removed = [];
		foreach ($current['hashes'] as $sourceId => $hash) {
			if (!array_key_exists($sourceId, $baseline)) {
				$added[] = $current['items'][$sourceId];
			} elseif (!hash_equals($baseline[$sourceId], $hash)) {
				$updated[] = $current['items'][$sourceId];
			}
		}
		foreach (array_keys($baseline) as $sourceId) {
			if (!array_key_exists($sourceId, $current['hashes'])) {
				$removed[] = ['sourceId' => $sourceId];
			}
		}
		usort($added, static fn (array $left, array $right): int => strcmp($left['sourceId'], $right['sourceId']));
		usort($updated, static fn (array $left, array $right): int => strcmp($left['sourceId'], $right['sourceId']));
		usort($removed, static fn (array $left, array $right): int => strcmp($left['sourceId'], $right['sourceId']));
		return ['added' => $added, 'updated' => $updated, 'removed' => $removed];
	}

	private static function createToken(string $username, array $baseline): string {
		self::refreshSubscriptionSnapshot($username, $baseline['subscriptions']);
		self::pruneStale($username);
		$token = 'st_' . Storage::randomId(24);
		Storage::writeJson(self::tokenPath($username, $token), ['created' => time(), 'baseline' => $baseline]);
		return $token;
	}

	private static function createSessionToken(string $username, string $sessionId, array $baseline): string {
		self::refreshSubscriptionSnapshot($username, $baseline['subscriptions']);
		self::pruneStale($username);
		$token = 'st_' . substr(hash('sha256', 'session:' . $sessionId), 0, 48);
		$path = self::tokenPath($username, $token);
		if (!is_file($path)) {
			Storage::writeJson($path, ['created' => time(), 'baseline' => $baseline]);
		}
		return $token;
	}

	private static function saveCheckpoint(string $username, string $sessionId, array $progress): string {
		$encoded = json_encode($progress, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
		$cursor = 'dc_' . substr(hash('sha256', $sessionId . "\0" . $encoded), 0, 40);
		$path = self::checkpointPath($username, $cursor);
		if (!is_file($path)) {
			Storage::writeJson($path, ['sessionId' => $sessionId, 'progress' => $progress]);
		}
		return $cursor;
	}

	private static function loadToken(string $username, string $token): array {
		if (!str_starts_with($token, 'st_') || !Storage::validToken($token, 20, 128)) {
			throw new Problem('validationFailed');
		}
		$record = Storage::readJson(self::tokenPath($username, $token));
		if ($record === null || !is_int($record['created'] ?? null) || $record['created'] <= time() - self::TOKEN_RETENTION_SECONDS) {
			throw new Problem('syncTokenExpired');
		}
		$baseline = $record['baseline'] ?? null;
		if (!is_array($baseline)
			|| !is_string($baseline['entryId'] ?? null)
			|| !self::validPair($baseline['lastModified'] ?? null)
			|| !self::validPair($baseline['lastUserModified'] ?? null)
			|| !is_string($baseline['subscriptions'] ?? null)) {
			throw new Problem('syncTokenExpired');
		}
		return $baseline;
	}

	private static function validPair(mixed $pair): bool {
		return $pair === null || (is_array($pair) && is_int($pair['value'] ?? null) && is_string($pair['id'] ?? null));
	}

	private static function saveSubscriptionsSnapshot(string $username, array $hashes): void {
		$hash = hash('sha256', json_encode($hashes, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR));
		$path = self::subscriptionPath($username, $hash);
		if (is_file($path)) {
			if (@touch($path)) {
				return;
			}
		}
		Storage::writeJson($path, $hashes);
	}

	private static function loadSubscriptionsSnapshot(string $username, string $hash): ?array {
		$path = self::subscriptionPath($username, $hash);
		$snapshot = Storage::readJson($path);
		if ($snapshot === null) {
			return null;
		}
		foreach ($snapshot as $key => $value) {
			if (!is_string($key) || !is_string($value)) {
				return null;
			}
		}
		@touch($path);
		return $snapshot;
	}

	private static function refreshSubscriptionSnapshot(string $username, string $hash): void {
		$path = self::subscriptionPath($username, $hash);
		if (is_file($path)) {
			@touch($path);
		}
	}

	private static function subscriptionSnapshotExists(string $username, string $hash): bool {
		return is_file(self::subscriptionPath($username, $hash));
	}

	private static function pruneStale(string $username): void {
		Storage::prune(Storage::subDirectory($username, 'tokens'), 'token-*.json', self::TOKEN_RETENTION_SECONDS);
		Storage::prune(Storage::subDirectory($username, 'sync'), 'session-*.json', self::SESSION_RETENTION_SECONDS);
		Storage::prune(Storage::subDirectory($username, 'sync'), 'checkpoint-*.json', self::SESSION_RETENTION_SECONDS);
		Storage::prune(Storage::subDirectory($username, 'subscriptions'), 'subs-*.json', self::TOKEN_RETENTION_SECONDS);
	}

	private static function writeSession(string $username, string $sessionId, array $session): void {
		Storage::writeJson(self::sessionPath($username, $sessionId), $session);
	}

	private static function tokenPath(string $username, string $token): string {
		return Storage::subDirectory($username, 'tokens') . '/token-' . hash('sha256', $token) . '.json';
	}

	private static function sessionPath(string $username, string $sessionId): string {
		return Storage::subDirectory($username, 'sync') . '/session-' . hash('sha256', $sessionId) . '.json';
	}

	private static function checkpointPath(string $username, string $cursor): string {
		return Storage::subDirectory($username, 'sync') . '/checkpoint-' . hash('sha256', $cursor) . '.json';
	}

	private static function subscriptionPath(string $username, string $hash): string {
		return Storage::subDirectory($username, 'subscriptions') . '/subs-' . $hash . '.json';
	}

	private static function emptyChanges(array $types): array {
		$changes = [];
		if (in_array('subscriptions', $types, true)) {
			$changes['subscriptions'] = ['added' => [], 'updated' => [], 'removed' => []];
		}
		if (in_array('content', $types, true)) {
			$changes['content'] = ['added' => [], 'updated' => []];
		}
		if (in_array('state', $types, true)) {
			$changes['state'] = [];
		}
		return $changes;
	}

	private static function comparePairs(?array $left, ?array $right): int {
		if ($left === null) {
			return $right === null ? 0 : -1;
		}
		if ($right === null) {
			return 1;
		}
		if ($left['value'] !== $right['value']) {
			return $left['value'] <=> $right['value'];
		}
		return Ids::compareIds($left['id'], $right['id']);
	}

	private static function incrementId(string $id): string {
		if (preg_match('/^[0-9]+$/D', $id) !== 1) {
			throw new Problem('internal');
		}
		$digits = str_split($id);
		for ($index = count($digits) - 1; $index >= 0; $index--) {
			if ($digits[$index] !== '9') {
				$digits[$index] = (string) ((int) $digits[$index] + 1);
				return implode('', $digits);
			}
			$digits[$index] = '0';
		}
		return '1' . implode('', $digits);
	}
}
