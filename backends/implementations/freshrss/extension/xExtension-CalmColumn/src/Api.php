<?php
declare(strict_types=1);

namespace CalmColumnFreshRssBackend;

final class Api {
	private const VERSION = '0.3.0';
	private const DEFAULT_PAGE_SIZE = 50;
	private const MAX_PAGE_SIZE = 200;
	private const DEFAULT_SUBSCRIPTION_PAGE_SIZE = 50;
	private const MAX_SUBSCRIPTION_PAGE_SIZE = 200;
	private const DEFAULT_CHANGE_PAGE_SIZE = 50;
	private const MAX_CHANGE_PAGE_SIZE = 200;
	private const MAX_REFRESH_SOURCE_IDS = 200;
	private const MAX_BATCH_STATE_ITEMS = 200;
	private const MAX_BODY_BYTES = 65_536;
	private const EXCERPT_LENGTH = 240;
	private const IDEMPOTENCY_TTL_SECONDS = 86_400;
	private const ARTICLE_FIELDS = ['articleId', 'sourceId', 'title', 'publishedAt', 'excerpt', 'originalUrl', 'state'];
	private const ARTICLE_VIEWS = ['feed', 'laterReadLater', 'laterInProgress', 'favourites', 'dismissed', 'source'];
	private const CHANGE_TYPES = ['subscriptions', 'content', 'state'];
	private const CHANGE_TYPE_ORDER = ['subscriptions', 'content', 'state'];

	private static ?string $rawBody = null;

	public static function handle(): void {
		header('Cache-Control: no-store');
		header('X-Content-Type-Options: nosniff');
		try {
			$segments = self::routeSegments();
			if ($segments === []) {
				$action = is_string($_GET['action'] ?? null) ? $_GET['action'] : '';
				if ($action === 'metadata') {
					self::respondJson(200, self::metadata());
					return;
				}
				throw new Problem('notFound');
			}
			$method = is_string($_SERVER['REQUEST_METHOD'] ?? null) ? strtoupper($_SERVER['REQUEST_METHOD']) : '';
			$routed = self::route($method, $segments);
			self::respondJson($routed[0], $routed[1], $routed[2] ?? []);
		} catch (Problem $problem) {
			self::respondProblem($problem);
		} catch (\Throwable $error) {
			if (class_exists('\Minz_Log')) {
				\Minz_Log::warning('CalmColumn extension API failure: ' . $error::class);
			}
			self::respondProblem(new Problem('internal'));
		}
	}

	private static function metadata(): array {
		$capabilities = [];
		foreach (self::capabilities()['capabilities'] as $name => $info) {
			if (($info['available'] ?? false) === true) {
				$capabilities[] = $name;
			}
		}
		return [
			'protocol' => 1,
			'extension_version' => self::VERSION,
			'implemented' => true,
			'capabilities' => $capabilities,
		];
	}

	private static function route(string $method, array $segments): array {
		$path = '/' . implode('/', $segments);
		if ($path === '/v1/service') {
			self::requireMethod($method, 'GET');
			return [200, self::service()];
		}
		if ($path === '/v1/capabilities') {
			self::requireMethod($method, 'GET');
			return [200, self::capabilities()];
		}
		if ($path === '/v1/subscriptions') {
			self::requireMethod($method, 'GET');
			$username = self::authenticate();
			return [200, self::subscriptions($username)];
		}
		if ($path === '/v1/articles') {
			self::requireMethod($method, 'GET');
			$username = self::authenticate();
			return [200, self::articles($username)];
		}
		if ($path === '/v1/changes') {
			self::requireMethod($method, 'GET');
			$username = self::authenticate();
			return [200, self::changes($username)];
		}
		if ($path === '/v1/refresh') {
			self::requireMethod($method, 'POST');
			$username = self::authenticate();
			return self::refreshResponse($username);
		}
		if (self::isDeferredPath($path)) {
			throw new Problem('unsupported');
		}
		throw new Problem('notFound');
	}

	private static function isDeferredPath(string $path): bool {
		$exact = [
			'/v1/counts',
			'/v1/metrics',
			'/v1/shared-items',
			'/v1/recommendations',
			'/v1/rankings',
			'/v1/events',
			'/v1/event-subscriptions',
			'/v1/notification-preferences',
			'/v1/preferences',
			'/v1/preferences/reset-presentation',
			'/v1/article-state',
			'/v1/tags',
			'/v1/labels',
		];
		return in_array($path, $exact, true)
			|| str_starts_with($path, '/v1/shared-items/')
			|| str_starts_with($path, '/v1/event-subscriptions/')
			|| str_starts_with($path, '/v1/articles/')
			|| str_starts_with($path, '/v1/tags/')
			|| str_starts_with($path, '/v1/labels/');
	}

	private static function routeSegments(): array {
		$pathInfo = '';
		foreach (['PATH_INFO', 'ORIG_PATH_INFO'] as $key) {
			if (isset($_SERVER[$key]) && is_string($_SERVER[$key]) && $_SERVER[$key] !== '') {
				$pathInfo = $_SERVER[$key];
				break;
			}
		}
		if ($pathInfo === '' && isset($_SERVER['REQUEST_URI']) && is_string($_SERVER['REQUEST_URI'])) {
			$uriPath = parse_url($_SERVER['REQUEST_URI'], PHP_URL_PATH);
			if (is_string($uriPath)) {
				$marker = '/api/misc.php';
				$position = strpos($uriPath, $marker);
				if ($position !== false) {
					$pathInfo = substr($uriPath, $position + strlen($marker));
				}
			}
		}
		$pathInfo = rawurldecode($pathInfo);
		$pathInfo = preg_replace('%^(/api)?(/misc\.php)?%', '', $pathInfo) ?? '';
		$segments = array_values(array_filter(explode('/', trim($pathInfo, '/')), static fn (string $segment): bool => $segment !== ''));
		if (($segments[0] ?? null) === 'CalmColumn') {
			array_shift($segments);
		}
		return $segments;
	}

	private static function authenticate(): string {
		$autoload = dirname(__DIR__, 2) . '/xExtension-ClientAuth/autoload.php';
		if (!is_file($autoload)) {
			throw new Problem('internal');
		}
		require_once $autoload;
		if (!class_exists(\FreshRssClientAuth\Token::class)) {
			throw new Problem('internal');
		}
		$username = \FreshRssClientAuth\Token::authenticate();
		if ($username === null) {
			throw new Problem('sessionExpired');
		}
		\FreshRSS_Context::initUser($username);
		if (!\FreshRSS_Context::hasUserConf()) {
			throw new Problem('sessionExpired');
		}
		return $username;
	}

	private static function service(): array {
		return [
			'service' => 'freshrss-extension',
			'contract' => ['name' => 'calmcolumn-backend', 'major' => 1, 'revision' => 2],
			'implementation' => ['name' => 'xExtension-CalmColumn', 'version' => self::VERSION],
			'limits' => [
				'defaultPageSize' => self::DEFAULT_PAGE_SIZE,
				'maxPageSize' => self::MAX_PAGE_SIZE,
				'defaultSubscriptionPageSize' => self::DEFAULT_SUBSCRIPTION_PAGE_SIZE,
				'maxSubscriptionPageSize' => self::MAX_SUBSCRIPTION_PAGE_SIZE,
				'defaultChangePageSize' => self::DEFAULT_CHANGE_PAGE_SIZE,
				'maxChangePageSize' => self::MAX_CHANGE_PAGE_SIZE,
				'maxRefreshSourceIds' => self::MAX_REFRESH_SOURCE_IDS,
				'maxBatchStateItems' => self::MAX_BATCH_STATE_ITEMS,
				'syncTokenRetentionSeconds' => Sync::TOKEN_RETENTION_SECONDS,
				'syncSessionRetentionSeconds' => Sync::SESSION_RETENTION_SECONDS,
			],
		];
	}

	private static function capabilities(): array {
		return [
			'capabilities' => [
				'serverPreferences' => ['available' => false],
				'deltaSync' => ['available' => true],
				'readerViews' => ['available' => true],
				'sparseFields' => ['available' => true],
				'articleContent' => ['available' => false],
				'readerStateWrites' => ['available' => false],
				'preferences' => ['available' => false],
				'batchState' => ['available' => false],
				'unreadCounts' => ['available' => false],
				'engagementMetrics' => ['available' => false],
				'socialSharing' => ['available' => false],
				'recommendations' => ['available' => false],
				'ranking' => ['available' => false],
				'eventStream' => ['available' => false],
				'webhookSubscriptions' => ['available' => false],
				'websub' => ['available' => false],
				'notifications' => ['available' => false],
				'tags' => ['available' => false],
			],
		];
	}

	private static function subscriptions(string $username): array {
		$limit = self::parseLimit('limit', self::DEFAULT_SUBSCRIPTION_PAGE_SIZE, self::MAX_SUBSCRIPTION_PAGE_SIZE);
		$cursorValue = self::queryValue('cursor');
		$cursor = $cursorValue === null ? null : Ids::decodeSubscriptionCursor($cursorValue);
		$items = [];
		foreach (\FreshRSS_Factory::createFeedDao()->listFeeds() as $feed) {
			$item = self::sourceItem($username, $feed);
			$items[] = ['title' => $item['title'], 'sourceId' => $item['sourceId'], 'item' => $item];
		}
		usort($items, static function (array $left, array $right): int {
			$title = strcmp($left['title'], $right['title']);
			return $title !== 0 ? $title : strcmp($left['sourceId'], $right['sourceId']);
		});
		if ($cursor !== null) {
			$items = array_values(array_filter($items, static function (array $entry) use ($cursor): bool {
				$title = strcmp($entry['title'], $cursor['title']);
				return $title > 0 || ($title === 0 && strcmp($entry['sourceId'], $cursor['sourceId']) > 0);
			}));
		}
		$hasMore = count($items) > $limit;
		if ($hasMore) {
			$items = array_slice($items, 0, $limit);
		}
		$pageItems = array_map(static fn (array $entry): array => $entry['item'], $items);
		$payload = ['items' => $pageItems];
		if ($hasMore && $items !== []) {
			$last = $items[count($items) - 1];
			$nextCursor = Ids::encodeSubscriptionCursor($last['title'], $last['sourceId']);
			$payload['links'] = ['next' => '?limit=' . $limit . '&cursor=' . rawurlencode($nextCursor)];
		}
		return $payload;
	}

	private static function articles(string $username): array {
		$view = self::queryValue('view') ?? 'feed';
		if (!in_array($view, self::ARTICLE_VIEWS, true)) {
			throw new Problem('validationFailed');
		}
		$showRead = self::parseShowRead();
		$limit = self::parseLimit('limit', self::DEFAULT_PAGE_SIZE, self::MAX_PAGE_SIZE);
		$fields = self::parseFields();
		$sourceId = self::queryValue('sourceId');
		$rawFeedId = null;
		if ($view === 'source') {
			if ($sourceId === null || $sourceId === '') {
				throw new Problem('validationFailed');
			}
			foreach (\FreshRSS_Factory::createFeedDao()->listFeeds() as $feed) {
				if (Ids::sourceId($username, $feed->id()) === $sourceId) {
					$rawFeedId = $feed->id();
					break;
				}
			}
			if ($rawFeedId === null) {
				throw new Problem('notFound');
			}
		} elseif ($sourceId !== null) {
			throw new Problem('validationFailed');
		}
		$context = hash('sha256', json_encode([
			'username' => $username,
			'view' => $view,
			'sourceId' => $sourceId ?? '',
			'showRead' => $showRead,
			'fields' => $fields,
		], JSON_THROW_ON_ERROR));
		$cursorValue = self::queryValue('cursor');
		$cursor = $cursorValue === null ? null : Ids::decodeCursor($cursorValue, $context);
		if ($view === 'laterReadLater' || $view === 'laterInProgress' || $view === 'dismissed') {
			return ['items' => []];
		}
		$state = $showRead ? \FreshRSS_Entry::STATE_ALL : \FreshRSS_Entry::STATE_NOT_READ;
		$type = match ($view) {
			'feed' => 'a',
			'favourites' => 'S',
			'source' => 'f',
			default => 'a',
		};
		$entries = [];
		$iterator = \FreshRSS_Factory::createEntryDao()->listWhere(
			type: $type,
			id: $rawFeedId ?? 0,
			state: $state,
			sort: 'date',
			order: 'DESC',
			continuation_id: $cursor === null ? '0' : $cursor[0],
			continuation_values: $cursor === null ? [] : [$cursor[1]],
			limit: $cursor === null ? $limit + 1 : $limit + 2,
			secondary_sort: 'id',
			secondary_sort_order: 'DESC',
		);
		foreach ($iterator as $entry) {
			if ($cursor !== null) {
				$date = (int) $entry->date(true);
				if ($date > $cursor[1] || ($date === $cursor[1] && Ids::compareIds($entry->id(), $cursor[0]) >= 0)) {
					continue;
				}
			}
			$entries[] = $entry;
		}
		$hasMore = count($entries) > $limit;
		if ($hasMore) {
			$entries = array_slice($entries, 0, $limit);
		}
		$items = [];
		foreach ($entries as $entry) {
			$items[] = self::articleItem($username, $entry, $fields);
		}
		$payload = ['items' => $items];
		if ($hasMore && $entries !== []) {
			$last = $entries[count($entries) - 1];
			$nextCursor = Ids::encodeCursor((string) $last->id(), (int) $last->date(true), $context);
			$params = ['view' => $view];
			if ($view === 'source') {
				$params['sourceId'] = $sourceId;
			}
			$params['showRead'] = $showRead ? 'true' : 'false';
			$params['limit'] = (string) $limit;
			if ($fields !== null) {
				$params['fields'] = implode(',', $fields);
			}
			$params['cursor'] = $nextCursor;
			$payload['links'] = ['next' => '?' . http_build_query($params, '', '&', PHP_QUERY_RFC3986)];
		}
		return $payload;
	}

	private static function changes(string $username): array {
		$cursor = self::queryValue('cursor');
		$since = self::queryValue('since');
		$typesValue = self::queryValue('types');
		$limitValue = self::queryValue('limit');
		if ($cursor !== null) {
			if ($cursor === '') {
				throw new Problem('validationFailed');
			}
			if ($since !== null || $typesValue !== null || $limitValue !== null) {
				throw new Problem('validationFailed');
			}
			return Sync::changes($username, null, [], $cursor, 0);
		}
		if ($since !== null && $since === '') {
			throw new Problem('validationFailed');
		}
		$requested = self::parseChangeTypes($typesValue);
		$limit = self::parseLimit('limit', self::DEFAULT_CHANGE_PAGE_SIZE, self::MAX_CHANGE_PAGE_SIZE);
		return Sync::changes($username, $since, $requested, null, $limit);
	}

	/** @return list<string> */
	private static function parseChangeTypes(?string $value): array {
		if ($value === null) {
			return self::CHANGE_TYPE_ORDER;
		}
		if ($value === '') {
			throw new Problem('validationFailed');
		}
		$requested = [];
		foreach (explode(',', $value) as $type) {
			if (!in_array($type, self::CHANGE_TYPES, true)) {
				throw new Problem('validationFailed');
			}
			$requested[$type] = true;
		}
		$ordered = [];
		foreach (self::CHANGE_TYPE_ORDER as $type) {
			if (isset($requested[$type])) {
				$ordered[] = $type;
			}
		}
		return $ordered;
	}

	private static function refreshResponse(string $username): array {
		$raw = self::requestRaw();
		self::jsonBody();
		$requestHash = hash('sha256', $raw);
		$key = self::idempotencyKey();
		if ($key === null) {
			return [200, self::refresh($username), []];
		}
		$directory = Storage::subDirectory($username, 'idempotency');
		$fileHash = hash('sha256', $key);
		$recordPath = $directory . '/key-' . $fileHash . '.json';
		$lockPath = $directory . '/refresh.lock';
		$lock = @fopen($lockPath, 'c');
		if ($lock === false) {
			throw new Problem('internal');
		}
		try {
			if (!flock($lock, LOCK_EX)) {
				throw new Problem('internal');
			}
			$record = Storage::readJson($recordPath);
			if ($record !== null && is_int($record['expires'] ?? null) && $record['expires'] > time()) {
				if (!is_string($record['requestHash'] ?? null) || !hash_equals($record['requestHash'], $requestHash)) {
					throw new Problem('conflict');
				}
				$payload = $record['payload'] ?? null;
				if (!is_array($payload)) {
					throw new Problem('internal');
				}
				return [200, $payload, ['Idempotency-Replayed' => 'true']];
			}
			$payload = self::refresh($username);
			Storage::writeJson($recordPath, [
				'created' => time(),
				'expires' => time() + self::IDEMPOTENCY_TTL_SECONDS,
				'requestHash' => $requestHash,
				'payload' => $payload,
			]);
			Storage::prune($directory, 'key-*.json', self::IDEMPOTENCY_TTL_SECONDS * 2);
		} finally {
			flock($lock, LOCK_UN);
			fclose($lock);
		}
		return [200, $payload, []];
	}

	private static function idempotencyKey(): ?string {
		$value = $_SERVER['HTTP_IDEMPOTENCY_KEY'] ?? null;
		if ($value === null) {
			return null;
		}
		if (!is_string($value) || $value === '' || strlen($value) > 255 || preg_match('/^[\x21-\x7E]+$/D', $value) !== 1) {
			throw new Problem('validationFailed');
		}
		return $value;
	}

	private static function refresh(string $username): array {
		$body = self::jsonBody();
		$sourceIds = null;
		if ($body !== null) {
			foreach (array_keys($body) as $key) {
				if ($key !== 'sourceIds' && !str_starts_with((string) $key, 'x-')) {
					throw new Problem('validationFailed');
				}
			}
			if (array_key_exists('sourceIds', $body)) {
				$rawIds = $body['sourceIds'];
				if (!is_array($rawIds) || !array_is_list($rawIds)) {
					throw new Problem('validationFailed');
				}
				if (count($rawIds) > self::MAX_REFRESH_SOURCE_IDS) {
					throw new Problem('validationFailed');
				}
				$sourceIds = [];
				foreach ($rawIds as $sourceId) {
					if (!is_string($sourceId)) {
						throw new Problem('validationFailed');
					}
					$sourceIds[] = $sourceId;
				}
			}
		}
		self::loadFeedController();
		$feeds = \FreshRSS_Factory::createFeedDao()->listFeeds();
		$matched = [];
		if ($sourceIds === null) {
			foreach ($feeds as $feed) {
				$matched[$feed->id()] = $feed->id();
			}
		} else {
			$wanted = array_fill_keys($sourceIds, true);
			foreach ($feeds as $feed) {
				if (isset($wanted[Ids::sourceId($username, $feed->id())])) {
					$matched[$feed->id()] = $feed->id();
				}
			}
		}
		$failures = [];
		foreach ($matched as $feedId) {
			$result = \FreshRSS_feed_Controller::actualizeFeedsAndCommit($feedId);
			if (!is_array($result) || !is_int($result[0] ?? null) || $result[0] < 1) {
				$failures[] = [
					'sourceId' => Ids::sourceId($username, $feedId),
					'code' => 'unavailable',
				];
			}
		}
		return ['failures' => $failures];
	}

	private static function loadFeedController(): void {
		if (!class_exists(\FreshRSS_feed_Controller::class)) {
			if (!defined('APP_PATH')) {
				throw new Problem('internal');
			}
			require_once APP_PATH . '/Controllers/feedController.php';
		}
		if (!class_exists(\FreshRSS_feed_Controller::class)) {
			throw new Problem('internal');
		}
	}

	public static function sourceItem(string $username, \FreshRSS_Feed $feed): array {
		$item = [
			'sourceId' => Ids::sourceId($username, $feed->id()),
			'title' => trim(html_entity_decode($feed->name(), ENT_QUOTES | ENT_HTML5, 'UTF-8')),
		];
		$siteUrl = self::optionalUrl($feed->website());
		if ($siteUrl !== null) {
			$item['siteUrl'] = $siteUrl;
		}
		$feedUrl = self::optionalUrl($feed->url(false));
		if ($feedUrl !== null) {
			$item['feedUrl'] = $feedUrl;
		}
		$iconUrl = self::optionalUrl($feed->favicon(true));
		if ($iconUrl !== null) {
			$item['iconUrl'] = $iconUrl;
		}
		return $item;
	}

	public static function articleItem(string $username, \FreshRSS_Entry $entry, ?array $fields = null): array {
		$item = [
			'articleId' => Ids::articleId($username, (string) $entry->id()),
			'sourceId' => Ids::sourceId($username, $entry->feedId()),
			'title' => trim(html_entity_decode($entry->title(), ENT_QUOTES | ENT_HTML5, 'UTF-8')),
			'publishedAt' => gmdate('Y-m-d\TH:i:s\Z', (int) $entry->date(true)),
		];
		$excerpt = self::excerpt($entry->content(false));
		if ($excerpt !== null) {
			$item['excerpt'] = $excerpt;
		}
		$originalUrl = self::optionalUrl($entry->link());
		if ($originalUrl !== null) {
			$item['originalUrl'] = $originalUrl;
		}
		$item['state'] = self::stateItem($entry);
		if ($fields === null) {
			return $item;
		}
		$projected = ['articleId' => $item['articleId']];
		foreach (self::ARTICLE_FIELDS as $field) {
			if ($field === 'articleId') {
				continue;
			}
			if (in_array($field, $fields, true) && array_key_exists($field, $item)) {
				$projected[$field] = $item[$field];
			}
		}
		return $projected;
	}

	public static function stateItem(\FreshRSS_Entry $entry): array {
		return [
			'readingState' => $entry->isRead() ? 'read' : 'unread',
			'readLater' => false,
			'starred' => $entry->isFavorite() === true,
			'dismissed' => false,
		];
	}

	/** @return list<string>|null */
	private static function parseFields(): ?array {
		$value = self::queryValue('fields');
		if ($value === null) {
			return null;
		}
		if ($value === '') {
			throw new Problem('validationFailed');
		}
		$requested = [];
		foreach (explode(',', $value) as $field) {
			if (!in_array($field, self::ARTICLE_FIELDS, true)) {
				throw new Problem('validationFailed');
			}
			$requested[$field] = true;
		}
		$ordered = [];
		foreach (self::ARTICLE_FIELDS as $field) {
			if (isset($requested[$field])) {
				$ordered[] = $field;
			}
		}
		return $ordered;
	}

	private static function parseLimit(string $name, int $default, int $maximum): int {
		$value = self::queryValue($name);
		if ($value === null) {
			return $default;
		}
		if (preg_match('/^[0-9]{1,3}$/D', $value) !== 1) {
			throw new Problem('validationFailed');
		}
		$limit = (int) $value;
		if ($limit < 1 || $limit > $maximum) {
			throw new Problem('validationFailed');
		}
		return $limit;
	}

	private static function parseShowRead(): bool {
		$value = self::queryValue('showRead');
		if ($value === null || $value === 'false') {
			return false;
		}
		if ($value === 'true') {
			return true;
		}
		throw new Problem('validationFailed');
	}

	private static function requestRaw(): string {
		if (self::$rawBody === null) {
			$raw = file_get_contents('php://input');
			if (!is_string($raw)) {
				throw new Problem('internal');
			}
			if (strlen($raw) > self::MAX_BODY_BYTES) {
				throw new Problem('validationFailed');
			}
			self::$rawBody = $raw;
		}
		return self::$rawBody;
	}

	private static function jsonBody(): ?array {
		$raw = self::requestRaw();
		if (trim($raw) === '') {
			return null;
		}
		try {
			$decoded = json_decode($raw, false, 64, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new Problem('validationFailed');
		}
		if (!$decoded instanceof \stdClass) {
			throw new Problem('validationFailed');
		}
		return get_object_vars($decoded);
	}

	private static function excerpt(string $html): ?string {
		$withoutHidden = preg_replace('/<(?:script|style)\b[^>]*>.*?<\/(?:script|style)>/is', ' ', $html) ?? $html;
		$spacedBlocks = preg_replace(
			'/<\/?(?:br|hr|address|article|aside|blockquote|dd|div|dl|dt|fieldset|figcaption|figure|footer|form|h[1-6]|header|li|main|nav|ol|p|pre|section|table|tbody|td|tfoot|th|thead|tr|ul)\b[^>]*>/i',
			' ',
			$withoutHidden,
		) ?? $withoutHidden;
		$text = preg_replace('/<[^>]+>/', '', $spacedBlocks) ?? $spacedBlocks;
		$text = html_entity_decode($text, ENT_QUOTES | ENT_HTML5, 'UTF-8');
		$text = preg_replace('/\s+/u', ' ', $text) ?? $text;
		$text = trim($text);
		if ($text === '') {
			return null;
		}
		return trim(mb_substr($text, 0, self::EXCERPT_LENGTH, 'UTF-8'));
	}

	private static function optionalUrl(?string $value): ?string {
		if ($value === null) {
			return null;
		}
		$decoded = trim(html_entity_decode($value, ENT_QUOTES | ENT_HTML5, 'UTF-8'));
		return $decoded === '' ? null : $decoded;
	}

	private static function queryValue(string $name): ?string {
		if (!array_key_exists($name, $_GET)) {
			return null;
		}
		$value = $_GET[$name];
		if (!is_string($value)) {
			throw new Problem('validationFailed');
		}
		return $value;
	}

	private static function requireMethod(string $actual, string $expected): void {
		if ($actual !== $expected) {
			throw new Problem('unsupported');
		}
	}

	private static function respondJson(int $status, array $payload, array $headers = []): void {
		$body = json_encode($payload, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
		if ($status === 200 && (($_SERVER['REQUEST_METHOD'] ?? '') === 'GET')) {
			$etag = '"' . hash('sha256', $body) . '"';
			header('ETag: ' . $etag);
			$ifNoneMatch = $_SERVER['HTTP_IF_NONE_MATCH'] ?? null;
			if (is_string($ifNoneMatch) && self::etagMatches($ifNoneMatch, $etag)) {
				http_response_code(304);
				return;
			}
		}
		http_response_code($status);
		header('Content-Type: application/json; charset=UTF-8');
		foreach ($headers as $name => $value) {
			header($name . ': ' . $value);
		}
		echo $body;
	}

	private static function etagMatches(string $header, string $etag): bool {
		foreach (explode(',', $header) as $candidate) {
			$candidate = trim($candidate);
			if ($candidate === '*') {
				return true;
			}
			if (str_starts_with($candidate, 'W/')) {
				$candidate = substr($candidate, 2);
			}
			if ($candidate === $etag) {
				return true;
			}
		}
		return false;
	}

	private static function respondProblem(Problem $problem): void {
		http_response_code($problem->status);
		header('Content-Type: application/problem+json; charset=UTF-8');
		if ($problem->retryAfter !== null) {
			header('Retry-After: ' . $problem->retryAfter);
		}
		echo json_encode($problem->payload(), JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
	}
}
