<?php
declare(strict_types=1);

use FreshRssClientAuth\Store;

function check(bool $condition, string $message): void {
	if (!$condition) {
		fwrite(STDERR, "Failed: {$message}\n");
		exit(1);
	}
}

function startPhpServer(string $router, array $environment): array {
	$socket = stream_socket_server('tcp://127.0.0.1:0', $errorCode, $errorMessage);
	if ($socket === false) {
		fwrite(STDERR, "Could not reserve port: {$errorMessage}\n");
		exit(1);
	}
	$address = (string) stream_socket_get_name($socket, false);
	fclose($socket);
	$port = (int) substr($address, strrpos($address, ':') + 1);
	$log = sys_get_temp_dir() . '/otium-ext-php-server-' . bin2hex(random_bytes(6)) . '.log';
	$process = proc_open(
		[PHP_BINARY, '-S', '127.0.0.1:' . $port, $router],
		[
			0 => ['pipe', 'r'],
			1 => ['file', $log, 'a'],
			2 => ['file', $log, 'a'],
		],
		$pipes,
		null,
		array_merge(getenv(), $environment),
	);
	if (!is_resource($process)) {
		fwrite(STDERR, "Could not start PHP server\n");
		exit(1);
	}
	fclose($pipes[0]);
	$deadline = microtime(true) + 5;
	$ready = false;
	while (microtime(true) < $deadline) {
		$connection = @fsockopen('127.0.0.1', $port, $errorCode, $errorMessage, 0.1);
		if (is_resource($connection)) {
			fclose($connection);
			$ready = true;
			break;
		}
		usleep(20_000);
	}
	if (!$ready) {
		proc_terminate($process);
		proc_close($process);
		$serverLog = is_file($log) ? (string) file_get_contents($log) : '';
		fwrite(STDERR, "PHP server did not start:\n{$serverLog}\n");
		exit(1);
	}
	return ['base' => 'http://127.0.0.1:' . $port, 'log' => $log, 'process' => $process];
}

function stopPhpServer(array $server): void {
	if (isset($server['process']) && is_resource($server['process'])) {
		proc_terminate($server['process']);
		proc_close($server['process']);
	}
	if (isset($server['log']) && is_string($server['log']) && is_file($server['log'])) {
		@unlink($server['log']);
	}
}

function httpRequest(string $method, string $url, ?string $body = null, array $headers = []): array {
	$curl = curl_init($url);
	if ($curl === false) {
		fwrite(STDERR, "Could not initialize curl\n");
		exit(1);
	}
	$options = [
		CURLOPT_RETURNTRANSFER => true,
		CURLOPT_HEADER => true,
		CURLOPT_CUSTOMREQUEST => $method,
		CURLOPT_HTTPHEADER => $headers,
		CURLOPT_FOLLOWLOCATION => false,
		CURLOPT_TIMEOUT => 5,
	];
	if ($body !== null) {
		$options[CURLOPT_POSTFIELDS] = $body;
	}
	curl_setopt_array($curl, $options);
	$raw = curl_exec($curl);
	if (!is_string($raw)) {
		$error = curl_error($curl);
		curl_close($curl);
		fwrite(STDERR, "HTTP request failed: {$error}\n");
		exit(1);
	}
	$status = (int) curl_getinfo($curl, CURLINFO_RESPONSE_CODE);
	$headerSize = (int) curl_getinfo($curl, CURLINFO_HEADER_SIZE);
	curl_close($curl);
	$responseHeaders = [];
	$headerText = substr($raw, 0, $headerSize);
	$lines = preg_split('/\r\n/', trim($headerText));
	foreach (is_array($lines) ? $lines : [] as $line) {
		if (!str_contains($line, ':')) {
			continue;
		}
		[$name, $value] = explode(':', $line, 2);
		$responseHeaders[strtolower(trim($name))] = trim($value);
	}
	$body = substr($raw, $headerSize);
	$tracePath = getenv('OTIUM_SCHEMA_TRACE');
	if (is_string($tracePath) && $tracePath !== '') {
		$traceRecord = [
			'method' => $method,
			'path' => is_string(parse_url($url, PHP_URL_PATH)) ? parse_url($url, PHP_URL_PATH) : '',
			'status' => $status,
			'contentType' => $responseHeaders['content-type'] ?? '',
			'body' => $body,
		];
		file_put_contents(
			$tracePath,
			json_encode($traceRecord, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n",
			FILE_APPEND | LOCK_EX,
		);
	}
	return [
		'status' => $status,
		'headers' => $responseHeaders,
		'body' => $body,
	];
}

function removeDirectory(string $directory): void {
	if (!is_dir($directory)) {
		return;
	}
	$iterator = new RecursiveIteratorIterator(
		new RecursiveDirectoryIterator($directory, FilesystemIterator::SKIP_DOTS),
		RecursiveIteratorIterator::CHILD_FIRST,
	);
	foreach ($iterator as $item) {
		if ($item->isDir()) {
			rmdir($item->getPathname());
		} else {
			unlink($item->getPathname());
		}
	}
	rmdir($directory);
}

function securityHeaders(array $response): void {
	check(($response['headers']['cache-control'] ?? '') === 'no-store', 'Cache-Control no-store');
	check(($response['headers']['x-content-type-options'] ?? '') === 'nosniff', 'X-Content-Type-Options nosniff');
}

function jsonBody(array $response): array {
	$decoded = json_decode($response['body'], true, 32, JSON_THROW_ON_ERROR);
	check(is_array($decoded), 'JSON object body');
	return $decoded;
}

function checkProblem(array $response, int $status, string $code): array {
	check($response['status'] === $status, "Problem status {$status} for {$code}");
	securityHeaders($response);
	check(
		($response['headers']['content-type'] ?? '') === 'application/problem+json; charset=UTF-8',
		'Problem content type',
	);
	$body = jsonBody($response);
	$slug = ltrim(strtolower((string) preg_replace('/[A-Z]/', '-$0', $code)), '-');
	$required = ['type', 'title', 'status', 'code'];
	foreach ($required as $key) {
		check(array_key_exists($key, $body), "Problem member {$key}");
	}
	foreach (array_keys($body) as $key) {
		check(in_array($key, ['type', 'title', 'status', 'code', 'retryAfter', 'fields'], true), 'Problem allowed members');
	}
	check($body['type'] === 'urn:otium:problem:' . $slug, "Problem type for {$code}");
	check(is_string($body['title']) && $body['title'] !== '', 'Problem title');
	check($body['status'] === $status, 'Problem status member');
	check($body['code'] === $code, "Problem code {$code}");
	if (array_key_exists('retryAfter', $body)) {
		check(is_int($body['retryAfter']), 'Problem retryAfter integer');
		check(($response['headers']['retry-after'] ?? null) === (string) $body['retryAfter'], 'Problem Retry-After header');
	}
	return $body;
}

function sourceIdFor(string $username, int|string $id): string {
	return 'src_' . substr(hash('sha256', 'source:' . $username . "\0" . $id), 0, 32);
}

function articleIdFor(string $username, string $id): string {
	return 'art_' . substr(hash('sha256', 'article:' . $username . "\0" . $id), 0, 32);
}

function writeJson(string $path, array $value): void {
	file_put_contents($path, json_encode($value, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR));
}

function readCalls(string $fixtureDir): array {
	$path = $fixtureDir . '/calls.jsonl';
	if (!is_file($path)) {
		return [];
	}
	$calls = [];
	foreach (file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
		$decoded = json_decode($line, true);
		if (is_array($decoded)) {
			$calls[] = $decoded;
		}
	}
	return $calls;
}

function resetCalls(string $fixtureDir): void {
	@unlink($fixtureDir . '/calls.jsonl');
}

$extensionRoot = dirname(__DIR__);
$schemaTracePath = getenv('OTIUM_SCHEMA_TRACE');
if (is_string($schemaTracePath) && $schemaTracePath !== '') {
	@unlink($schemaTracePath);
}
$dataPath = sys_get_temp_dir() . '/otium-extension-data-' . bin2hex(random_bytes(8));
$fixturePath = sys_get_temp_dir() . '/otium-extension-fixture-' . bin2hex(random_bytes(8));
if (!mkdir($dataPath, 0700, true) || !mkdir($fixturePath, 0700, true)) {
	fwrite(STDERR, "Could not create temp directories\n");
	exit(1);
}
define('DATA_PATH', $dataPath);
require $extensionRoot . '/xExtension-ClientAuth/autoload.php';
require $extensionRoot . '/xExtension-Otium/autoload.php';

$t5 = (int) gmmktime(12, 0, 0, 1, 5, 2026);
$t4 = (int) gmmktime(11, 0, 0, 1, 4, 2026);
$t3 = (int) gmmktime(10, 0, 0, 1, 3, 2026);
$t2 = (int) gmmktime(9, 0, 0, 1, 2, 2026);
$t6 = (int) gmmktime(13, 0, 0, 1, 6, 2026);

writeJson($fixturePath . '/users.json', [
	'alice' => ['enabled' => true],
	'bob' => ['enabled' => true],
	'disabled' => ['enabled' => false],
	'boom' => ['enabled' => true],
]);
writeJson($fixturePath . '/feeds-alice.json', [
	[
		'id' => 1,
		'name' => 'Alpha Feed',
		'website' => 'https://alpha.example/home',
		'url' => 'https://alpha.example/feed.xml',
		'favicon' => 'https://fresh.example/f.php?h=alpha&amp;t=1',
	],
	[
		'id' => 2,
		'name' => 'Beta &amp; Feed',
		'website' => '',
		'url' => '',
		'favicon' => '',
	],
]);
writeJson($fixturePath . '/feeds-bob.json', [
	[
		'id' => 7,
		'name' => 'Bob&#39;s Feed',
		'website' => 'https://bob.example/',
		'url' => 'https://bob.example/feed.xml',
		'favicon' => 'https://fresh.example/f.php?h=bob',
	],
]);
$aliceEntries = [
	[
		'id' => '106',
		'feedId' => 1,
		'title' => 'First post',
		'date' => $t5,
		'content' => '<p>Hello &amp; welcome <a href="https://alpha.example/ref"><strong>world</strong></a>!</p><p>Next <em>inline</em> line<img src="x.png" alt="ignored caption"></p><script>ignored()</script><style>.hidden{}</style><p>Final</p>',
		'link' => 'https://alpha.example/post-1?x=1&amp;y=2',
		'isRead' => false,
		'isFavorite' => true,
	],
	[
		'id' => '105',
		'feedId' => 2,
		'title' => 'Second post',
		'date' => $t4,
		'content' => '<p>' . str_repeat('word ', 100) . '</p>',
		'link' => '',
		'isRead' => true,
		'isFavorite' => false,
	],
	[
		'id' => '104',
		'feedId' => 1,
		'title' => 'Third post',
		'date' => $t4,
		'content' => '',
		'link' => 'https://alpha.example/post-3',
		'isRead' => false,
		'isFavorite' => false,
	],
	[
		'id' => '103',
		'feedId' => 2,
		'title' => 'Fourth post',
		'date' => $t3,
		'content' => "<p>   spaced   text\n\nwith lines </p>",
		'link' => 'https://alpha.example/post-4',
		'isRead' => false,
		'isFavorite' => false,
	],
	[
		'id' => '102',
		'feedId' => 1,
		'title' => 'Fifth &quot;post&quot; &amp; more',
		'date' => $t2,
		'content' => '<p>Last article</p>',
		'link' => 'https://alpha.example/post-5',
		'isRead' => true,
		'isFavorite' => true,
	],
];
writeJson($fixturePath . '/entries-alice.json', $aliceEntries);
writeJson($fixturePath . '/entries-bob.json', [
	[
		'id' => '701',
		'feedId' => 7,
		'title' => 'Bob post',
		'date' => $t5,
		'content' => '<p>Bob text</p>',
		'link' => 'https://bob.example/post',
		'isRead' => false,
		'isFavorite' => false,
	],
]);

$server = startPhpServer(
	__DIR__ . '/otium-router.php',
	[
		'OTIUM_TEST_DATA_PATH' => $dataPath,
		'OTIUM_TEST_FIXTURE_PATH' => $fixturePath,
	],
);
try {
	$aliceToken = Store::issueToken('alice', 'otium')['token'];
	$bobToken = Store::issueToken('bob', 'otium')['token'];
	$disabledToken = Store::issueToken('disabled', 'otium')['token'];
	$boomToken = Store::issueToken('boom', 'otium')['token'];
	$aliceAuth = ['Authorization: Bearer ' . $aliceToken];
	$bobAuth = ['Authorization: Bearer ' . $bobToken];
	$api = $server['base'] . '/api/misc.php/Otium/v1';

	$service = httpRequest('GET', $api . '/service');
	check($service['status'] === 200, 'service unauthenticated');
	securityHeaders($service);
	check(
		($service['headers']['content-type'] ?? '') === 'application/json; charset=UTF-8',
		'service content type',
	);
	check(jsonBody($service) === [
		'service' => 'freshrss-extension',
		'contract' => ['name' => 'otium-backend', 'major' => 1, 'revision' => 2],
		'implementation' => ['name' => 'xExtension-Otium', 'version' => '0.3.0'],
		'limits' => [
			'defaultPageSize' => 50,
			'maxPageSize' => 200,
			'defaultSubscriptionPageSize' => 50,
			'maxSubscriptionPageSize' => 200,
			'defaultChangePageSize' => 50,
			'maxChangePageSize' => 200,
			'maxRefreshSourceIds' => 200,
			'maxBatchStateItems' => 200,
			'syncTokenRetentionSeconds' => 604800,
			'syncSessionRetentionSeconds' => 3600,
		],
	], 'service payload');

	$capabilities = httpRequest('GET', $api . '/capabilities');
	check($capabilities['status'] === 200, 'capabilities unauthenticated');
	securityHeaders($capabilities);
	check(
		jsonBody($capabilities) === ['capabilities' => [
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
		]],
		'capabilities payload',
	);

	checkProblem(httpRequest('POST', $api . '/service'), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/refresh'), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/unknown'), 404, 'notFound');
	checkProblem(httpRequest('GET', $api . '/counts', null, $aliceAuth), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/events', null, $aliceAuth), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/preferences', null, $aliceAuth), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/tags', null, $aliceAuth), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/labels', null, $aliceAuth), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/articles/' . articleIdFor('alice', '106'), null, $aliceAuth), 405, 'unsupported');

	$legacyMetadata = httpRequest('GET', $server['base'] . '/api/misc.php?ext=Otium&action=metadata');
	checkProblem($legacyMetadata, 404, 'notFound');
	check(!str_contains($legacyMetadata['body'], 'extension_version'), 'legacy metadata route removed');

	checkProblem(httpRequest('GET', $api . '/subscriptions'), 401, 'sessionExpired');
	checkProblem(
		httpRequest('GET', $api . '/subscriptions', null, ['Authorization: Bearer invalid-token']),
		401,
		'sessionExpired',
	);
	checkProblem(
		httpRequest('GET', $api . '/subscriptions', null, ['Authorization: Basic abc']),
		401,
		'sessionExpired',
	);
	checkProblem(httpRequest('GET', $api . '/articles?view=feed'), 401, 'sessionExpired');
	checkProblem(httpRequest('POST', $api . '/refresh', '{}'), 401, 'sessionExpired');

	$disabledResponse = httpRequest('GET', $api . '/subscriptions', null, [
		'Authorization: Bearer ' . $disabledToken,
	]);
	checkProblem($disabledResponse, 401, 'sessionExpired');
	check(Store::findToken($disabledToken) === null, 'disabled account token is cleaned up');

	$internal = httpRequest('GET', $api . '/subscriptions', null, [
		'Authorization: Bearer ' . $boomToken,
	]);
	checkProblem($internal, 500, 'internal');
	check(!str_contains($internal['body'], 'SECRET-FAILURE-MESSAGE'), 'internal error hides raw message');

	$alphaSource = sourceIdFor('alice', 1);
	$betaSource = sourceIdFor('alice', 2);
	$bobSource = sourceIdFor('bob', 7);

	$subscriptions = httpRequest('GET', $api . '/subscriptions', null, $aliceAuth);
	check($subscriptions['status'] === 200, 'alice subscriptions');
	securityHeaders($subscriptions);
	$subscriptionsBody = jsonBody($subscriptions);
	check(array_keys($subscriptionsBody) === ['items'], 'subscriptions only items');
	check(count($subscriptionsBody['items']) === 2, 'alice subscriptions count');
	$alpha = $subscriptionsBody['items'][0];
	$beta = $subscriptionsBody['items'][1];
	check($alpha === [
		'sourceId' => $alphaSource,
		'title' => 'Alpha Feed',
		'siteUrl' => 'https://alpha.example/home',
		'feedUrl' => 'https://alpha.example/feed.xml',
		'iconUrl' => 'https://fresh.example/f.php?h=alpha&t=1',
	], 'alpha subscription shape');
	check($beta === [
		'sourceId' => $betaSource,
		'title' => 'Beta & Feed',
	], 'beta omits missing optional fields');
	check(!str_contains($subscriptions['body'], '"sourceId":"1"'), 'numeric source ids hidden');
	check(preg_match('/^src_[0-9a-f]{32}$/D', $alphaSource) === 1, 'source id format');
	check($alphaSource !== sourceIdFor('bob', 1), 'source ids are scoped by signed-in user');
	check(articleIdFor('alice', '106') !== articleIdFor('bob', '106'), 'article ids are scoped by signed-in user');

	$bobSubscriptions = jsonBody(httpRequest('GET', $api . '/subscriptions', null, $bobAuth));
	check(count($bobSubscriptions['items']) === 1, 'bob has own subscriptions');
	check($bobSubscriptions['items'][0]['sourceId'] === $bobSource, 'bob source id');
	check($bobSubscriptions['items'][0]['title'] === "Bob's Feed", 'bob feed title');

	$firstSubsPageResponse = httpRequest('GET', $api . '/subscriptions?limit=1', null, $aliceAuth);
	check($firstSubsPageResponse['status'] === 200, 'subscriptions first page');
	$firstSubsPage = jsonBody($firstSubsPageResponse);
	check(count($firstSubsPage['items']) === 1, 'subscriptions page limit');
	check($firstSubsPage['items'][0]['sourceId'] === $alphaSource, 'subscriptions sorted title');
	check(str_starts_with($firstSubsPage['links']['next'] ?? '', '?limit=1&cursor='), 'subscriptions next link');
	$secondSubsPage = jsonBody(httpRequest(
		'GET',
		$api . '/subscriptions' . $firstSubsPage['links']['next'],
		null,
		$aliceAuth,
	));
	check(count($secondSubsPage['items']) === 1, 'subscriptions second page size');
	check($secondSubsPage['items'][0]['sourceId'] === $betaSource, 'subscriptions second page item');
	check(!array_key_exists('links', $secondSubsPage), 'subscriptions final page no links');
	checkProblem(httpRequest('GET', $api . '/subscriptions?cursor=***', null, $aliceAuth), 400, 'validationFailed');
	checkProblem(httpRequest('GET', $api . '/subscriptions?limit=201', null, $aliceAuth), 400, 'validationFailed');

	$subscriptionsEtagResponse = httpRequest('GET', $api . '/subscriptions', null, $aliceAuth);
	$subscriptionsEtag = $subscriptionsEtagResponse['headers']['etag'] ?? '';
	check(preg_match('/^"[0-9a-f]{64}"$/D', $subscriptionsEtag) === 1, 'subscriptions etag header');
	$notModifiedSubscriptions = httpRequest(
		'GET',
		$api . '/subscriptions',
		null,
		array_merge($aliceAuth, ['If-None-Match: ' . $subscriptionsEtag]),
	);
	check($notModifiedSubscriptions['status'] === 304, 'subscriptions conditional 304');
	securityHeaders($notModifiedSubscriptions);
	check($notModifiedSubscriptions['body'] === '', '304 has no body');
	check(($notModifiedSubscriptions['headers']['etag'] ?? '') === $subscriptionsEtag, '304 keeps etag');

	$defaultArticle = httpRequest('GET', $api . '/articles?limit=1', null, $aliceAuth);
	check($defaultArticle['status'] === 200, 'articles default view and showRead');
	$defaultItems = jsonBody($defaultArticle)['items'];
	check(count($defaultItems) === 1 && $defaultItems[0]['articleId'] === articleIdFor('alice', '106'), 'default feed order');

	$firstPageResponse = httpRequest(
		'GET',
		$api . '/articles?view=feed&limit=2',
		null,
		$aliceAuth,
	);
	check($firstPageResponse['status'] === 200, 'articles first page');
	securityHeaders($firstPageResponse);
	$firstPage = jsonBody($firstPageResponse);
	check(array_keys($firstPage) === ['items', 'links'], 'first page items and links');
	check(count($firstPage['items']) === 2, 'first page size');
	$firstItem = $firstPage['items'][0];
	$secondItem = $firstPage['items'][1];
	check($firstItem === [
		'articleId' => articleIdFor('alice', '106'),
		'sourceId' => $alphaSource,
		'title' => 'First post',
		'publishedAt' => gmdate('Y-m-d\TH:i:s\Z', $t5),
		'excerpt' => 'Hello & welcome world! Next inline line Final',
		'originalUrl' => 'https://alpha.example/post-1?x=1&y=2',
		'state' => [
			'readingState' => 'unread',
			'readLater' => false,
			'starred' => true,
			'dismissed' => false,
		],
	], 'article item mapping');
	check($secondItem['articleId'] === articleIdFor('alice', '104'), 'same-date secondary id order');
	check($secondItem['sourceId'] === $alphaSource, 'second item source');
	check(!array_key_exists('excerpt', $secondItem), 'empty excerpt omitted');
	check($secondItem['originalUrl'] === 'https://alpha.example/post-3', 'second item url');
	check($secondItem['state'] === [
		'readingState' => 'unread',
		'readLater' => false,
		'starred' => false,
		'dismissed' => false,
	], 'second item state');
	$nextLink = $firstPage['links']['next'];
	check(
		str_starts_with($nextLink, '?view=feed&showRead=false&limit=2&cursor='),
		'next link query',
	);
	checkProblem(
		httpRequest('GET', $api . '/articles' . $nextLink, null, $bobAuth),
		400,
		'validationFailed',
	);

	$secondPage = jsonBody(httpRequest('GET', $api . '/articles' . $nextLink, null, $aliceAuth));
	check(count($secondPage['items']) === 1, 'second unread page one item');
	check($secondPage['items'][0]['articleId'] === articleIdFor('alice', '103'), 'second page cursor continues');
	check(
		$secondPage['items'][0]['excerpt'] === 'spaced text with lines',
		'excerpt whitespace normalized',
	);
	check(!array_key_exists('links', $secondPage), 'no next link on last page');

	$readPage1 = jsonBody(httpRequest(
		'GET',
		$api . '/articles?view=feed&showRead=true&limit=2',
		null,
		$aliceAuth,
	));
	check(
		array_column($readPage1['items'], 'articleId') === [articleIdFor('alice', '106'), articleIdFor('alice', '105')],
		'showRead page 1',
	);
	$longExcerpt = $readPage1['items'][1]['excerpt'];
	check(strlen($longExcerpt) <= 240, 'excerpt length capped');
	check(!str_contains($longExcerpt, '<') && !str_contains($longExcerpt, '&'), 'excerpt plain text');
	check($readPage1['items'][1]['state']['readingState'] === 'read', 'read state mapping');
	check(!array_key_exists('originalUrl', $readPage1['items'][1]), 'empty original url omitted');
	$readPage2 = jsonBody(httpRequest(
		'GET',
		$api . '/articles' . $readPage1['links']['next'],
		null,
		$aliceAuth,
	));
	check(
		array_column($readPage2['items'], 'articleId') === [articleIdFor('alice', '104'), articleIdFor('alice', '103')],
		'showRead page 2',
	);
	$readPage3 = jsonBody(httpRequest(
		'GET',
		$api . '/articles' . $readPage2['links']['next'],
		null,
		$aliceAuth,
	));
	check(
		array_column($readPage3['items'], 'articleId') === [articleIdFor('alice', '102')],
		'showRead page 3',
	);
	check(!array_key_exists('links', $readPage3), 'showRead final page no links');
	check($readPage3['items'][0]['title'] === 'Fifth "post" & more', 'article title entity decoding');
	check($readPage3['items'][0]['state']['starred'] === true, 'starred state mapping');
	check(
		preg_match('/^art_[0-9a-f]{32}$/D', $readPage1['items'][0]['articleId']) === 1,
		'article id format',
	);

	$invalidQueries = [
		'view=starred',
		'view=',
		'view=source',
		'view=source&sourceId=',
		'view=feed&sourceId=' . $alphaSource,
		'showRead=yes',
		'showRead=1',
		'limit=0',
		'limit=201',
		'limit=abc',
		'limit=1.5',
		'fields=',
		'fields=unknown',
		'fields=title,unknown',
		'cursor=***',
		'cursor=bad',
		'cursor=' . rawurlencode(base64_encode('bad')),
		'cursor=' . rawurlencode(base64_encode('0:123')),
		'cursor=' . rawurlencode(base64_encode('123:abc')),
	];
	foreach ($invalidQueries as $query) {
		checkProblem(httpRequest('GET', $api . '/articles?' . $query, null, $aliceAuth), 400, 'validationFailed');
	}

	$bobArticles = jsonBody(httpRequest('GET', $api . '/articles', null, $bobAuth));
	check(count($bobArticles['items']) === 1, 'bob articles are scoped');
	check($bobArticles['items'][0]['articleId'] === articleIdFor('bob', '701'), 'bob article id');
	check($bobArticles['items'][0]['sourceId'] === $bobSource, 'bob article source');

	$favouriteUnread = jsonBody(httpRequest('GET', $api . '/articles?view=favourites', null, $aliceAuth));
	check(array_column($favouriteUnread['items'], 'articleId') === [articleIdFor('alice', '106')], 'favourites hides read by default');
	$favouriteAll = jsonBody(httpRequest(
		'GET',
		$api . '/articles?view=favourites&showRead=true',
		null,
		$aliceAuth,
	));
	check(
		array_column($favouriteAll['items'], 'articleId') === [articleIdFor('alice', '106'), articleIdFor('alice', '102')],
		'favourites with read',
	);
	$sourceView = jsonBody(httpRequest(
		'GET',
		$api . '/articles?view=source&sourceId=' . rawurlencode($alphaSource),
		null,
		$aliceAuth,
	));
	check(
		array_column($sourceView['items'], 'articleId') === [articleIdFor('alice', '106'), articleIdFor('alice', '104')],
		'source view unread',
	);
	$sourceViewAll = jsonBody(httpRequest(
		'GET',
		$api . '/articles?view=source&sourceId=' . rawurlencode($alphaSource) . '&showRead=true',
		null,
		$aliceAuth,
	));
	check(
		array_column($sourceViewAll['items'], 'articleId') === [articleIdFor('alice', '106'), articleIdFor('alice', '104'), articleIdFor('alice', '102')],
		'source view with read',
	);
	checkProblem(
		httpRequest('GET', $api . '/articles?view=source&sourceId=' . rawurlencode($bobSource), null, $aliceAuth),
		404,
		'notFound',
	);
	foreach (['laterReadLater', 'laterInProgress', 'dismissed'] as $emptyView) {
		$emptyPage = jsonBody(httpRequest('GET', $api . '/articles?view=' . $emptyView, null, $aliceAuth));
		check($emptyPage === ['items' => []], $emptyView . ' is empty');
	}
	$sparseArticles = jsonBody(httpRequest(
		'GET',
		$api . '/articles?fields=title,articleId&limit=1',
		null,
		$aliceAuth,
	));
	check(
		$sparseArticles['items'][0] === ['articleId' => articleIdFor('alice', '106'), 'title' => 'First post'],
		'sparse article fields projection',
	);
	$articlesEtagResponse = httpRequest('GET', $api . '/articles?limit=1', null, $aliceAuth);
	$articlesEtag = $articlesEtagResponse['headers']['etag'] ?? '';
	check(preg_match('/^"[0-9a-f]{64}"$/D', $articlesEtag) === 1, 'articles etag header');
	$notModifiedArticles = httpRequest(
		'GET',
		$api . '/articles?limit=1',
		null,
		array_merge($aliceAuth, ['If-None-Match: ' . $articlesEtag]),
	);
	check($notModifiedArticles['status'] === 304, 'articles conditional 304');
	check($notModifiedArticles['body'] === '', 'articles 304 has no body');

	resetCalls($fixturePath);
	$refreshResponse = httpRequest('POST', $api . '/refresh', '{}', array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($refreshResponse['status'] === 200, 'refresh completed synchronously');
	securityHeaders($refreshResponse);
	check(jsonBody($refreshResponse) === ['failures' => []], 'refresh outcome');
	$calls = readCalls($fixturePath);
	check(count($calls) === 2, 'all feeds actualized individually');
	check($calls[0]['method'] === 'actualizeFeedsAndCommit' && $calls[0]['feedId'] === 1, 'first feed actualized');
	check($calls[1]['method'] === 'actualizeFeedsAndCommit' && $calls[1]['feedId'] === 2, 'second feed actualized');
	checkProblem(
		httpRequest('GET', $api . '/refresh/' . str_repeat('a', 32), null, $aliceAuth),
		404,
		'notFound',
	);
	checkProblem(httpRequest('GET', $api . '/refresh/not-a-job', null, $aliceAuth), 404, 'notFound');

	writeJson($fixturePath . '/refresh-fail.json', [2]);
	resetCalls($fixturePath);
	$partialFailure = httpRequest('POST', $api . '/refresh', '{}', array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($partialFailure['status'] === 200, 'partial refresh completed');
	check(jsonBody($partialFailure) === [
		'failures' => [
			['sourceId' => $betaSource, 'code' => 'unavailable'],
		],
	], 'partial refresh outcome includes failed source');
	$calls = readCalls($fixturePath);
	check(count($calls) === 2, 'partial refresh still actualizes other feeds');
	unlink($fixturePath . '/refresh-fail.json');

	resetCalls($fixturePath);
	$selectedBody = json_encode([
		'sourceIds' => [$betaSource, 'src_' . str_repeat('0', 32)],
	], JSON_THROW_ON_ERROR);
	$selectedRefresh = httpRequest('POST', $api . '/refresh', $selectedBody, array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($selectedRefresh['status'] === 200, 'selected refresh completed');
	check(jsonBody($selectedRefresh) === ['failures' => []], 'selected refresh outcome');
	$calls = readCalls($fixturePath);
	check(count($calls) === 1 && $calls[0]['method'] === 'actualizeFeedsAndCommit', 'selected feed actualized');
	check($calls[0]['feedId'] === 2, 'selected feed id mapped');

	resetCalls($fixturePath);
	$emptySelection = httpRequest('POST', $api . '/refresh', '{"sourceIds":[]}', array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($emptySelection['status'] === 200, 'empty selection completed');
	check(jsonBody($emptySelection) === ['failures' => []], 'empty selection outcome');
	check(readCalls($fixturePath) === [], 'empty selection actualizes nothing');

	resetCalls($fixturePath);
	$unknownSelection = httpRequest(
		'POST',
		$api . '/refresh',
		json_encode(['sourceIds' => [$bobSource]], JSON_THROW_ON_ERROR),
		array_merge($aliceAuth, ['Content-Type: application/json']),
	);
	check($unknownSelection['status'] === 200, 'foreign source selection completed');
	check(jsonBody($unknownSelection) === ['failures' => []], 'foreign source selection outcome');
	check(readCalls($fixturePath) === [], 'unknown source ids ignored');

	foreach ([
		'{',
		'[]',
		'{"sourceIds":"nope"}',
		'{"sourceIds":[1]}',
		'{"sourceIds":{}}',
		'{"unknown":true}',
	] as $invalidBody) {
		$response = httpRequest('POST', $api . '/refresh', $invalidBody, array_merge($aliceAuth, [
			'Content-Type: application/json',
		]));
		checkProblem($response, 400, 'validationFailed');
	}

	$retryProblem = new \OtiumFreshRssBackend\Problem('rateLimited');
	check($retryProblem->status === 429 && $retryProblem->retryAfter === 5, 'rate limited problem retry metadata');
	check(($retryProblem->payload()['retryAfter'] ?? null) === 5, 'rate limited problem retry body');

	resetCalls($fixturePath);
	$idempotentHeaders = array_merge($aliceAuth, [
		'Content-Type: application/json',
		'Idempotency-Key: refresh-key-1',
	]);
	$firstIdempotent = httpRequest('POST', $api . '/refresh', '{}', $idempotentHeaders);
	check($firstIdempotent['status'] === 200, 'idempotent refresh first status');
	check(!isset($firstIdempotent['headers']['idempotency-replayed']), 'first refresh not replayed');
	check(count(readCalls($fixturePath)) === 2, 'first idempotent refresh actualized');
	resetCalls($fixturePath);
	$replayed = httpRequest('POST', $api . '/refresh', '{}', $idempotentHeaders);
	check($replayed['status'] === 200, 'idempotent refresh replay status');
	check(($replayed['headers']['idempotency-replayed'] ?? '') === 'true', 'idempotent replay header');
	check(jsonBody($replayed) === ['failures' => []], 'idempotent replay body');
	check(readCalls($fixturePath) === [], 'idempotent replay does not actualize');
	$mismatch = httpRequest('POST', $api . '/refresh', '{"sourceIds":[]}', $idempotentHeaders);
	checkProblem($mismatch, 409, 'conflict');
	$idempotencyDirectory = $dataPath . '/extensions-data/Otium/users/' . hash('sha256', 'alice') . '/idempotency';
	$sharedLock = $idempotencyDirectory . '/refresh.lock';
	check(is_file($sharedLock), 'shared idempotency lock created');
	check(touch($sharedLock, time() - 200000), 'shared idempotency lock aged');
	$pruneRefresh = httpRequest('POST', $api . '/refresh', '{}', array_merge($aliceAuth, [
		'Content-Type: application/json',
		'Idempotency-Key: refresh-key-prune',
	]));
	check($pruneRefresh['status'] === 200, 'refresh with aged shared lock completes');
	check(is_file($sharedLock), 'shared idempotency lock is never pruned while in use');
	$extensionBody = httpRequest('POST', $api . '/refresh', '{"x-trace":"abc"}', array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($extensionBody['status'] === 200, 'extension body members ignored');
	$tooManyIds = json_encode(['sourceIds' => array_fill(0, 201, $alphaSource)], JSON_THROW_ON_ERROR);
	checkProblem(
		httpRequest('POST', $api . '/refresh', $tooManyIds, array_merge($aliceAuth, [
			'Content-Type: application/json',
		])),
		400,
		'validationFailed',
	);

	$baselineChangesResponse = httpRequest('GET', $api . '/changes', null, $aliceAuth);
	check($baselineChangesResponse['status'] === 200, 'changes baseline status');
	securityHeaders($baselineChangesResponse);
	check(preg_match('/^"[0-9a-f]{64}"$/D', $baselineChangesResponse['headers']['etag'] ?? '') === 1, 'changes etag');
	$baselineChanges = jsonBody($baselineChangesResponse);
	check(array_keys($baselineChanges) === ['changes', 'nextToken'], 'changes baseline keys');
	check($baselineChanges['changes'] === [
		'subscriptions' => ['added' => [], 'updated' => [], 'removed' => []],
		'content' => ['added' => [], 'updated' => []],
		'state' => [],
	], 'changes baseline empty sections');
	$baselineToken = $baselineChanges['nextToken'];
	check(is_string($baselineToken) && str_starts_with($baselineToken, 'st_'), 'changes baseline token');
	$subscriptionsDirectory = $dataPath . '/extensions-data/Otium/users/' . hash('sha256', 'alice') . '/subscriptions';
	$subscriptionSnapshots = glob($subscriptionsDirectory . '/subs-*.json');
	check(is_array($subscriptionSnapshots) && count($subscriptionSnapshots) === 1, 'subscription snapshot stored');
	$agedSubscriptionSnapshot = time() - \OtiumFreshRssBackend\Sync::TOKEN_RETENTION_SECONDS + 60;
	check(touch($subscriptionSnapshots[0], $agedSubscriptionSnapshot), 'subscription snapshot aged');
	$refreshedBaseline = jsonBody(httpRequest(
		'GET',
		$api . '/changes?types=subscriptions',
		null,
		$aliceAuth,
	));
	check(is_string($refreshedBaseline['nextToken'] ?? null), 'baseline reuses subscription snapshot');
	check(filemtime($subscriptionSnapshots[0]) > $agedSubscriptionSnapshot, 'delta token refreshes subscription snapshot retention');

	$updatedEntries = $aliceEntries;
	foreach ($updatedEntries as $index => $entry) {
		if ($entry['id'] === '106') {
			$updatedEntries[$index]['lastModified'] = $t6;
			$updatedEntries[$index]['lastUserModified'] = $t6;
			$updatedEntries[$index]['isRead'] = true;
		}
	}
	$updatedEntries[] = [
		'id' => '107',
		'feedId' => 1,
		'title' => 'New post',
		'date' => $t6,
		'content' => '<p>Fresh content</p>',
		'link' => 'https://alpha.example/post-6',
		'isRead' => false,
		'isFavorite' => false,
		'lastModified' => $t6,
		'lastUserModified' => $t6,
	];
	writeJson($fixturePath . '/entries-alice.json', $updatedEntries);

	$stateOnly = jsonBody(httpRequest(
		'GET',
		$api . '/changes?since=' . rawurlencode($baselineToken) . '&types=state',
		null,
		$aliceAuth,
	));
	check(array_keys($stateOnly['changes']) === ['state'], 'state only delta section');
	check(count($stateOnly['changes']['state']) === 2, 'state only delta count');
	check($stateOnly['changes']['state'][0]['articleId'] === articleIdFor('alice', '107'), 'new article state delta article');
	check($stateOnly['changes']['state'][1]['articleId'] === articleIdFor('alice', '106'), 'state delta article');
	check($stateOnly['changes']['state'][1]['state']['readingState'] === 'read', 'state delta reading state');
	$stateToken = $stateOnly['nextToken'];
	$contentAfterState = jsonBody(httpRequest(
		'GET',
		$api . '/changes?since=' . rawurlencode($stateToken) . '&types=content',
		null,
		$aliceAuth,
	));
	check(array_keys($contentAfterState['changes']) === ['content'], 'content delta section');
	check(
		array_column($contentAfterState['changes']['content']['added'], 'articleId') === [articleIdFor('alice', '107')],
		'content added after state-only token',
	);
	check(
		array_column($contentAfterState['changes']['content']['updated'], 'articleId') === [articleIdFor('alice', '106')],
		'content updated after state-only token',
	);

	$retryStartUrl = $api . '/changes?since=' . rawurlencode($baselineToken) . '&types=content,state&limit=1';
	$retryStart = jsonBody(httpRequest('GET', $retryStartUrl, null, $aliceAuth));
	check(isset($retryStart['links']['next']), 'delta retry start has a continuation cursor');
	$retryCursorUrl = $api . '/changes' . $retryStart['links']['next'];
	$firstContinuation = httpRequest('GET', $retryCursorUrl, null, $aliceAuth);
	$replayedContinuation = httpRequest('GET', $retryCursorUrl, null, $aliceAuth);
	check($firstContinuation['status'] === 200, 'delta continuation status');
	check($replayedContinuation['status'] === 200, 'delta continuation replay status');
	check($firstContinuation['body'] === $replayedContinuation['body'], 'delta continuation replay returns same page');

	$url = $api . '/changes?since=' . rawurlencode($baselineToken) . '&types=content,state&limit=1';
	$collected = ['added' => [], 'updated' => [], 'state' => []];
	$pages = 0;
	$nextToken = null;
	while (true) {
		$pageResponse = httpRequest('GET', $url, null, $aliceAuth);
		check($pageResponse['status'] === 200, 'changes page status');
		$page = jsonBody($pageResponse);
		$pages++;
		foreach ($page['changes']['content']['added'] ?? [] as $item) {
			$collected['added'][] = $item['articleId'];
		}
		foreach ($page['changes']['content']['updated'] ?? [] as $item) {
			$collected['updated'][] = $item['articleId'];
		}
		foreach ($page['changes']['state'] ?? [] as $item) {
			$collected['state'][] = $item['articleId'];
		}
		if (isset($page['links']['next'])) {
			$url = $api . '/changes' . $page['links']['next'];
			continue;
		}
		$nextToken = $page['nextToken'] ?? null;
		break;
	}
	check($pages > 1 && $pages <= 10, 'changes paginates');
	check($collected['added'] === [articleIdFor('alice', '107')], 'changes content added');
	check($collected['updated'] === [articleIdFor('alice', '106')], 'changes content updated');
	check($collected['state'] === [articleIdFor('alice', '107'), articleIdFor('alice', '106')], 'changes state changed');
	check(is_string($nextToken) && $nextToken !== $baselineToken, 'changes next token');
	$afterChanges = jsonBody(httpRequest(
		'GET',
		$api . '/changes?since=' . rawurlencode($nextToken) . '&types=content,state',
		null,
		$aliceAuth,
	));
	check($afterChanges['changes'] === ['content' => ['added' => [], 'updated' => []], 'state' => []], 'changes caught up');

	$subsBaseline = jsonBody(httpRequest(
		'GET',
		$api . '/changes?types=subscriptions',
		null,
		$aliceAuth,
	))['nextToken'];
	writeJson($fixturePath . '/feeds-alice.json', [
		[
			'id' => 2,
			'name' => 'Beta Renamed',
			'website' => '',
			'url' => '',
			'favicon' => '',
		],
		[
			'id' => 3,
			'name' => 'Gamma Feed',
			'website' => 'https://gamma.example/',
			'url' => 'https://gamma.example/feed.xml',
			'favicon' => '',
		],
	]);
	$subsDelta = jsonBody(httpRequest(
		'GET',
		$api . '/changes?since=' . rawurlencode($subsBaseline) . '&types=subscriptions',
		null,
		$aliceAuth,
	));
	check(
		array_column($subsDelta['changes']['subscriptions']['added'], 'sourceId') === [sourceIdFor('alice', 3)],
		'subscription delta added',
	);
	check(
		array_column($subsDelta['changes']['subscriptions']['updated'], 'title') === ['Beta Renamed'],
		'subscription delta updated',
	);
	check(
		$subsDelta['changes']['subscriptions']['removed'] === [['sourceId' => $alphaSource]],
		'subscription delta removed',
	);
	$contractFixture = json_decode(
		(string) file_get_contents(dirname(__DIR__, 5) . '/contracts/backend/openapi/fixtures/change-removed-subscription.json'),
		true,
		32,
		JSON_THROW_ON_ERROR,
	);
	check(
		array_keys($subsDelta['changes']['subscriptions']['removed'][0]) === array_keys($contractFixture['changes']['subscriptions']['removed'][0]),
		'removed subscription matches contract fixture shape',
	);
	$afterSubs = jsonBody(httpRequest(
		'GET',
		$api . '/changes?since=' . rawurlencode($subsDelta['nextToken']) . '&types=subscriptions',
		null,
		$aliceAuth,
	));
	check(
		$afterSubs['changes']['subscriptions'] === ['added' => [], 'updated' => [], 'removed' => []],
		'subscription delta caught up',
	);

	checkProblem(httpRequest('GET', $api . '/changes?since=bad', null, $aliceAuth), 400, 'validationFailed');
	checkProblem(
		httpRequest('GET', $api . '/changes?since=st_' . str_repeat('a', 32), null, $aliceAuth),
		409,
		'syncTokenExpired',
	);
	checkProblem(httpRequest('GET', $api . '/changes?types=unknown', null, $aliceAuth), 400, 'validationFailed');
	checkProblem(httpRequest('GET', $api . '/changes?types=', null, $aliceAuth), 400, 'validationFailed');
	checkProblem(httpRequest('GET', $api . '/changes?cursor=***', null, $aliceAuth), 400, 'validationFailed');
	checkProblem(httpRequest('GET', $api . '/changes?limit=0', null, $aliceAuth), 400, 'validationFailed');
} finally {
	stopPhpServer($server);
	removeDirectory($dataPath);
	removeDirectory($fixturePath);
}
