<?php
declare(strict_types=1);

$dataPath = getenv('OTIUM_TEST_DATA_PATH');
$fixturePath = getenv('OTIUM_TEST_FIXTURE_PATH');
if (!is_string($dataPath) || $dataPath === '' || !is_string($fixturePath) || $fixturePath === '') {
	http_response_code(500);
	exit;
}
define('DATA_PATH', $dataPath);

function fixturePath(): string {
	return (string) getenv('OTIUM_TEST_FIXTURE_PATH');
}

final class FreshRSS_UserConfiguration {
	public function __construct(public bool $enabled) {}

	public static function getForUser(string $username): ?self {
		$raw = @file_get_contents(fixturePath() . '/users.json');
		$users = is_string($raw) ? json_decode($raw, true) : null;
		if (!is_array($users) || !array_key_exists($username, $users)) {
			return null;
		}
		return new self((bool) ($users[$username]['enabled'] ?? false));
	}
}

final class FreshRSS_user_Controller {
	public static function checkUsername(string $username): bool {
		$raw = @file_get_contents(fixturePath() . '/users.json');
		$users = is_string($raw) ? json_decode($raw, true) : null;
		return is_array($users) && array_key_exists($username, $users);
	}
}

final class FreshRSS_Context {
	public static ?string $currentUser = null;
	public static ?FreshRSS_UserConfiguration $userConf = null;

	public static function initUser(string $username = '', bool $userMustExist = true): void {
		self::$currentUser = $username;
		self::$userConf = $userMustExist ? FreshRSS_UserConfiguration::getForUser($username) : null;
	}

	public static function hasUserConf(): bool {
		return self::$userConf !== null;
	}
}

final class Minz_Log {
	public static function warning(string $message): void {}
}

final class FreshRSS_Feed {
	public function __construct(private array $data) {}

	public function id(): int {
		return (int) $this->data['id'];
	}

	public function name(bool $raw = false): string {
		return (string) ($this->data['name'] ?? '');
	}

	public function website(bool $fallback = false): string {
		return (string) ($this->data['website'] ?? '');
	}

	public function url(bool $includeCredentials = true): string {
		if ($includeCredentials) {
			return 'https://user:secret@feed.example/' . ($this->data['url'] ?? '');
		}
		return (string) ($this->data['url'] ?? '');
	}

	public function favicon(bool $absolute = false): string {
		return (string) ($this->data['favicon'] ?? '');
	}
}

final class FreshRSS_Entry {
	public const STATE_READ = 1;
	public const STATE_NOT_READ = 2;
	public const STATE_ALL = 3;

	public function __construct(private array $data) {}

	public function id(): string {
		return (string) $this->data['id'];
	}

	public function feedId(): int {
		return (int) $this->data['feedId'];
	}

	public function title(): string {
		return (string) $this->data['title'];
	}

	public function date(bool $raw = false): int|string {
		return $raw ? (int) $this->data['date'] : gmdate('Y-m-d', (int) $this->data['date']);
	}

	public function content(bool $withEnclosures = true, bool $allowDuplicateEnclosures = false): string {
		return (string) ($this->data['content'] ?? '');
	}

	public function link(bool $raw = false): string {
		return (string) ($this->data['link'] ?? '');
	}

	public function isRead(): ?bool {
		return (bool) ($this->data['isRead'] ?? false);
	}

	public function isFavorite(): ?bool {
		return (bool) ($this->data['isFavorite'] ?? false);
	}
}

final class FreshRSS_BooleanSearch {}

final class FreshRSS_FeedDAO {
	public function __construct(private string $username) {}

	public function listFeeds(): array {
		$raw = @file_get_contents(fixturePath() . '/feeds-' . $this->username . '.json');
		$rows = is_string($raw) ? json_decode($raw, true) : [];
		$feeds = [];
		foreach (is_array($rows) ? $rows : [] as $row) {
			$feed = new FreshRSS_Feed($row);
			$feeds[$feed->id()] = $feed;
		}
		return $feeds;
	}
}

final class FreshRSS_EntryDAO {
	public function __construct(private string $username) {}

	public function listWhere(
		string $type = 'a',
		int $id = 0,
		int $state = FreshRSS_Entry::STATE_ALL,
		?FreshRSS_BooleanSearch $filters = null,
		string $id_min = '0',
		string $id_max = '0',
		string $sort = 'id',
		string $order = 'DESC',
		string $continuation_id = '0',
		array $continuation_values = [],
		int $limit = 1,
		int $offset = 0,
		string $secondary_sort = 'id',
		string $secondary_sort_order = 'DESC',
	): \Traversable {
		$raw = @file_get_contents(fixturePath() . '/entries-' . $this->username . '.json');
		$rows = is_string($raw) ? json_decode($raw, true) : [];
		$entries = [];
		foreach (is_array($rows) ? $rows : [] as $row) {
			$entry = new FreshRSS_Entry($row);
			$read = $entry->isRead() === true;
			if ($state === FreshRSS_Entry::STATE_NOT_READ && $read) {
				continue;
			}
			if ($state === FreshRSS_Entry::STATE_READ && !$read) {
				continue;
			}
			if ($continuation_id !== '0' && isset($continuation_values[0])) {
				$cursorDate = (int) $continuation_values[0];
				$date = (int) $row['date'];
				if (!($date < $cursorDate || ($date === $cursorDate && (int) $entry->id() < (int) $continuation_id))) {
					continue;
				}
			}
			$entries[] = $entry;
		}
		usort($entries, static function (FreshRSS_Entry $left, FreshRSS_Entry $right): int {
			$leftDate = (int) $left->date(true);
			$rightDate = (int) $right->date(true);
			if ($leftDate !== $rightDate) {
				return $rightDate <=> $leftDate;
			}
			return (int) $right->id() <=> (int) $left->id();
		});
		if ($offset > 0) {
			$entries = array_slice($entries, $offset);
		}
		if ($limit > 0) {
			$entries = array_slice($entries, 0, $limit);
		}
		foreach ($entries as $entry) {
			yield $entry;
		}
	}
}

final class FreshRSS_feed_Controller {
	public static function actualizeFeeds(
		?int $feed_id = null,
		?string $feed_url = null,
		?int $maxFeeds = null,
		?object $simplePiePush = null,
		string $selfUrl = '',
	): array {
		file_put_contents(
			fixturePath() . '/calls.jsonl',
			json_encode(['method' => 'actualizeFeeds', 'feedId' => $feed_id], JSON_THROW_ON_ERROR) . "\n",
			FILE_APPEND | LOCK_EX,
		);
		return [1, null, 0, []];
	}

	public static function actualizeFeedsAndCommit(?int $feed_id = null): array {
		file_put_contents(
			fixturePath() . '/calls.jsonl',
			json_encode(['method' => 'actualizeFeedsAndCommit', 'feedId' => $feed_id], JSON_THROW_ON_ERROR) . "\n",
			FILE_APPEND | LOCK_EX,
		);
		$raw = @file_get_contents(fixturePath() . '/refresh-fail.json');
		$failing = is_string($raw) ? json_decode($raw, true) : null;
		if (is_array($failing) && in_array($feed_id, $failing, true)) {
			return [0, null, 0, []];
		}
		return [1, null, 0, []];
	}

	public static function commitNewEntries(): int {
		file_put_contents(
			fixturePath() . '/calls.jsonl',
			json_encode(['method' => 'commitNewEntries'], JSON_THROW_ON_ERROR) . "\n",
			FILE_APPEND | LOCK_EX,
		);
		return 0;
	}
}

final class FreshRSS_Factory {
	public static function createFeedDao(?string $username = null): FreshRSS_FeedDAO {
		$user = $username ?? FreshRSS_Context::$currentUser ?? '';
		if ($user === 'boom') {
			throw new \RuntimeException('SECRET-FAILURE-MESSAGE');
		}
		return new FreshRSS_FeedDAO($user);
	}

	public static function createEntryDao(?string $username = null): FreshRSS_EntryDAO {
		$user = $username ?? FreshRSS_Context::$currentUser ?? '';
		if ($user === 'boom') {
			throw new \RuntimeException('SECRET-FAILURE-MESSAGE');
		}
		return new FreshRSS_EntryDAO($user);
	}
}

$path = parse_url(is_string($_SERVER['REQUEST_URI'] ?? null) ? $_SERVER['REQUEST_URI'] : '/', PHP_URL_PATH);
if (!is_string($path) || !str_starts_with($path, '/api/misc.php')) {
	http_response_code(404);
	exit;
}
$_SERVER['PATH_INFO'] = substr($path, strlen('/api/misc.php'));
$extensionRoot = dirname(__DIR__);
require $extensionRoot . '/xExtension-Otium/autoload.php';
\OtiumFreshRssBackend\Api::handle();
