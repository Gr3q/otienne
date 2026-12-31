<?php
declare(strict_types=1);

namespace OtiumFreshRssBackend;

final class Api {
	private const VERSION = '0.2.0';
	private const DEFAULT_PAGE_SIZE = 50;
	private const MAX_PAGE_SIZE = 200;
	private const MAX_BODY_BYTES = 65_536;
	private const EXCERPT_LENGTH = 240;

	public static function handle(): void {
		header('Cache-Control: no-store');
		header('X-Content-Type-Options: nosniff');
		try {
			$method = is_string($_SERVER['REQUEST_METHOD'] ?? null) ? strtoupper($_SERVER['REQUEST_METHOD']) : '';
			[$status, $payload] = self::route($method, self::routeSegments());
			self::respondJson($status, $payload);
		} catch (Problem $problem) {
			self::respondProblem($problem);
		} catch (\Throwable $error) {
			if (class_exists('\Minz_Log')) {
				\Minz_Log::warning('Otium extension API failure: ' . $error::class);
			}
			self::respondProblem(new Problem('internal'));
		}
	}

	private static function route(string $method, array $segments): array {
		$path = '/' . implode('/', $segments);
		if ($path === '/v1/service') {
			self::requireMethod($method, 'GET');
			return [200, self::service()];
		}
		if ($path === '/v1/capabilities') {
			self::requireMethod($method, 'GET');
			return [200, ['capabilities' => ['serverPreferences' => ['available' => false]]]];
		}
		if ($path === '/v1/subscriptions') {
			self::requireMethod($method, 'GET');
			self::authenticate();
			return [200, self::subscriptions()];
		}
		if ($path === '/v1/articles') {
			self::requireMethod($method, 'GET');
			self::authenticate();
			return [200, self::articles()];
		}
		if ($path === '/v1/refresh') {
			self::requireMethod($method, 'POST');
			$username = self::authenticate();
			return [202, ['jobId' => self::refresh($username)]];
		}
		if (count($segments) === 3 && $segments[0] === 'v1' && $segments[1] === 'refresh' && $segments[2] !== '') {
			self::requireMethod($method, 'GET');
			$username = self::authenticate();
			return [200, Jobs::find($username, $segments[2])];
		}
		throw new Problem('notFound');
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
		if (($segments[0] ?? null) === 'Otium') {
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
			'contract' => ['name' => 'otium-backend', 'major' => 1, 'revision' => 1],
			'implementation' => ['name' => 'xExtension-Otium', 'version' => self::VERSION],
			'limits' => ['defaultPageSize' => self::DEFAULT_PAGE_SIZE, 'maxPageSize' => self::MAX_PAGE_SIZE],
		];
	}

	private static function subscriptions(): array {
		$feeds = \FreshRSS_Factory::createFeedDao()->listFeeds();
		$items = [];
		foreach ($feeds as $feed) {
			$item = [
				'sourceId' => Ids::sourceId($feed->id()),
				'title' => trim($feed->name()),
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
			$items[] = $item;
		}
		return ['items' => $items];
	}

	private static function articles(): array {
		$view = self::queryValue('view') ?? 'feed';
		if ($view !== 'feed') {
			throw new Problem('validationFailed');
		}
		$showReadValue = self::queryValue('showRead');
		if ($showReadValue === null) {
			$showRead = false;
		} elseif ($showReadValue === 'true') {
			$showRead = true;
		} elseif ($showReadValue === 'false') {
			$showRead = false;
		} else {
			throw new Problem('validationFailed');
		}
		$limitValue = self::queryValue('limit');
		if ($limitValue === null) {
			$limit = self::DEFAULT_PAGE_SIZE;
		} else {
			if (preg_match('/^[0-9]{1,3}$/D', $limitValue) !== 1) {
				throw new Problem('validationFailed');
			}
			$limit = (int) $limitValue;
			if ($limit < 1 || $limit > self::MAX_PAGE_SIZE) {
				throw new Problem('validationFailed');
			}
		}
		$cursorValue = self::queryValue('cursor');
		$cursor = $cursorValue === null ? null : Ids::decodeCursor($cursorValue);
		$state = $showRead ? \FreshRSS_Entry::STATE_ALL : \FreshRSS_Entry::STATE_NOT_READ;
		$entries = [];
		$iterator = \FreshRSS_Factory::createEntryDao()->listWhere(
			type: 'a',
			state: $state,
			sort: 'date',
			order: 'DESC',
			continuation_id: $cursor === null ? '0' : $cursor[0],
			continuation_values: $cursor === null ? [] : [$cursor[1]],
			limit: $limit + 1,
			secondary_sort: 'id',
			secondary_sort_order: 'DESC',
		);
		foreach ($iterator as $entry) {
			$entries[] = $entry;
		}
		$hasMore = count($entries) > $limit;
		if ($hasMore) {
			$entries = array_slice($entries, 0, $limit);
		}
		$items = [];
		foreach ($entries as $entry) {
			$items[] = self::article($entry);
		}
		$payload = ['items' => $items];
		if ($hasMore && $entries !== []) {
			$last = $entries[count($entries) - 1];
			$nextCursor = Ids::encodeCursor((string) $last->id(), (int) $last->date(true));
			$payload['links'] = [
				'next' => '?view=feed&showRead=' . ($showRead ? 'true' : 'false')
					. '&limit=' . $limit . '&cursor=' . rawurlencode($nextCursor),
			];
		}
		return $payload;
	}

	private static function article(\FreshRSS_Entry $entry): array {
		$item = [
			'articleId' => Ids::articleId((string) $entry->id()),
			'sourceId' => Ids::sourceId($entry->feedId()),
			'title' => $entry->title(),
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
		$item['state'] = [
			'readingState' => $entry->isRead() ? 'read' : 'unread',
			'readLater' => false,
			'starred' => $entry->isFavorite() === true,
			'dismissed' => false,
		];
		return $item;
	}

	private static function refresh(string $username): string {
		$body = self::jsonBody();
		$sourceIds = null;
		if ($body !== null) {
			foreach (array_keys($body) as $key) {
				if ($key !== 'sourceIds') {
					throw new Problem('validationFailed');
				}
			}
			if (array_key_exists('sourceIds', $body)) {
				$rawIds = $body['sourceIds'];
				if (!is_array($rawIds) || !array_is_list($rawIds)) {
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
				if (isset($wanted[Ids::sourceId($feed->id())])) {
					$matched[$feed->id()] = $feed->id();
				}
			}
		}
		foreach ($matched as $feedId) {
			\FreshRSS_feed_Controller::actualizeFeedsAndCommit($feedId);
		}
		return Jobs::create($username);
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

	private static function jsonBody(): ?array {
		$raw = file_get_contents('php://input');
		if (!is_string($raw)) {
			throw new Problem('internal');
		}
		if (strlen($raw) > self::MAX_BODY_BYTES) {
			throw new Problem('validationFailed');
		}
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

	private static function respondJson(int $status, array $payload): void {
		http_response_code($status);
		header('Content-Type: application/json; charset=UTF-8');
		echo json_encode($payload, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
	}

	private static function respondProblem(Problem $problem): void {
		http_response_code($problem->status);
		header('Content-Type: application/problem+json; charset=UTF-8');
		echo json_encode($problem->payload(), JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
	}
}
