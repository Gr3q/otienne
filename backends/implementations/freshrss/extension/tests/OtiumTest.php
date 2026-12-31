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
	return [
		'status' => $status,
		'headers' => $responseHeaders,
		'body' => substr($raw, $headerSize),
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
	check(array_keys($body) === ['type', 'title', 'status', 'code'], 'Problem closed members');
	check($body['type'] === 'urn:otium:problem:' . $slug, "Problem type for {$code}");
	check(is_string($body['title']) && $body['title'] !== '', 'Problem title');
	check($body['status'] === $status, 'Problem status member');
	check($body['code'] === $code, "Problem code {$code}");
	return $body;
}

function sourceIdFor(int|string $id): string {
	return 'src_' . substr(hash('sha256', 'source:' . $id), 0, 32);
}

function articleIdFor(string $id): string {
	return 'art_' . substr(hash('sha256', 'article:' . $id), 0, 32);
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
$dataPath = sys_get_temp_dir() . '/otium-extension-data-' . bin2hex(random_bytes(8));
$fixturePath = sys_get_temp_dir() . '/otium-extension-fixture-' . bin2hex(random_bytes(8));
if (!mkdir($dataPath, 0700, true) || !mkdir($fixturePath, 0700, true)) {
	fwrite(STDERR, "Could not create temp directories\n");
	exit(1);
}
define('DATA_PATH', $dataPath);
require $extensionRoot . '/xExtension-ClientAuth/autoload.php';

$t5 = (int) gmmktime(12, 0, 0, 1, 5, 2026);
$t4 = (int) gmmktime(11, 0, 0, 1, 4, 2026);
$t3 = (int) gmmktime(10, 0, 0, 1, 3, 2026);
$t2 = (int) gmmktime(9, 0, 0, 1, 2, 2026);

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
		'name' => 'Beta Feed',
		'website' => '',
		'url' => '',
		'favicon' => '',
	],
]);
writeJson($fixturePath . '/feeds-bob.json', [
	[
		'id' => 7,
		'name' => 'Bob Feed',
		'website' => 'https://bob.example/',
		'url' => 'https://bob.example/feed.xml',
		'favicon' => 'https://fresh.example/f.php?h=bob',
	],
]);
writeJson($fixturePath . '/entries-alice.json', [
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
		'title' => 'Fifth post',
		'date' => $t2,
		'content' => '<p>Last article</p>',
		'link' => 'https://alpha.example/post-5',
		'isRead' => true,
		'isFavorite' => true,
	],
]);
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
		'contract' => ['name' => 'otium-backend', 'major' => 1, 'revision' => 1],
		'implementation' => ['name' => 'xExtension-Otium', 'version' => '0.2.0'],
		'limits' => ['defaultPageSize' => 50, 'maxPageSize' => 200],
	], 'service payload');

	$capabilities = httpRequest('GET', $api . '/capabilities');
	check($capabilities['status'] === 200, 'capabilities unauthenticated');
	securityHeaders($capabilities);
	check(
		jsonBody($capabilities) === ['capabilities' => ['serverPreferences' => ['available' => false]]],
		'capabilities payload',
	);

	checkProblem(httpRequest('POST', $api . '/service'), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/refresh'), 405, 'unsupported');
	checkProblem(httpRequest('GET', $api . '/unknown'), 404, 'notFound');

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

	$alphaSource = sourceIdFor(1);
	$betaSource = sourceIdFor(2);
	$bobSource = sourceIdFor(7);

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
		'title' => 'Beta Feed',
	], 'beta omits missing optional fields');
	check(!str_contains($subscriptions['body'], '"sourceId":"1"'), 'numeric source ids hidden');
	check(preg_match('/^src_[0-9a-f]{32}$/D', $alphaSource) === 1, 'source id format');

	$bobSubscriptions = jsonBody(httpRequest('GET', $api . '/subscriptions', null, $bobAuth));
	check(count($bobSubscriptions['items']) === 1, 'bob has own subscriptions');
	check($bobSubscriptions['items'][0]['sourceId'] === $bobSource, 'bob source id');
	check($bobSubscriptions['items'][0]['title'] === 'Bob Feed', 'bob feed title');

	$defaultArticle = httpRequest('GET', $api . '/articles?limit=1', null, $aliceAuth);
	check($defaultArticle['status'] === 200, 'articles default view and showRead');
	$defaultItems = jsonBody($defaultArticle)['items'];
	check(count($defaultItems) === 1 && $defaultItems[0]['articleId'] === articleIdFor('106'), 'default feed order');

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
		'articleId' => articleIdFor('106'),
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
	check($secondItem['articleId'] === articleIdFor('104'), 'same-date secondary id order');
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

	$secondPage = jsonBody(httpRequest('GET', $api . '/articles' . $nextLink, null, $aliceAuth));
	check(count($secondPage['items']) === 1, 'second unread page one item');
	check($secondPage['items'][0]['articleId'] === articleIdFor('103'), 'second page cursor continues');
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
		array_column($readPage1['items'], 'articleId') === [articleIdFor('106'), articleIdFor('105')],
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
		array_column($readPage2['items'], 'articleId') === [articleIdFor('104'), articleIdFor('103')],
		'showRead page 2',
	);
	$readPage3 = jsonBody(httpRequest(
		'GET',
		$api . '/articles' . $readPage2['links']['next'],
		null,
		$aliceAuth,
	));
	check(
		array_column($readPage3['items'], 'articleId') === [articleIdFor('102')],
		'showRead page 3',
	);
	check(!array_key_exists('links', $readPage3), 'showRead final page no links');
	check($readPage3['items'][0]['state']['starred'] === true, 'starred state mapping');
	check(
		preg_match('/^art_[0-9a-f]{32}$/D', $readPage1['items'][0]['articleId']) === 1,
		'article id format',
	);

	$invalidQueries = [
		'view=starred',
		'view=',
		'showRead=yes',
		'showRead=1',
		'limit=0',
		'limit=201',
		'limit=abc',
		'limit=1.5',
		'cursor=***',
		'cursor=' . rawurlencode(base64_encode('bad')),
		'cursor=' . rawurlencode(base64_encode('0:123')),
		'cursor=' . rawurlencode(base64_encode('123:abc')),
	];
	foreach ($invalidQueries as $query) {
		checkProblem(httpRequest('GET', $api . '/articles?' . $query, null, $aliceAuth), 400, 'validationFailed');
	}

	$bobArticles = jsonBody(httpRequest('GET', $api . '/articles', null, $bobAuth));
	check(count($bobArticles['items']) === 1, 'bob articles are scoped');
	check($bobArticles['items'][0]['articleId'] === articleIdFor('701'), 'bob article id');
	check($bobArticles['items'][0]['sourceId'] === $bobSource, 'bob article source');

	resetCalls($fixturePath);
	$refreshResponse = httpRequest('POST', $api . '/refresh', '{}', array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($refreshResponse['status'] === 202, 'refresh accepted');
	securityHeaders($refreshResponse);
	$refreshBody = jsonBody($refreshResponse);
	check(array_keys($refreshBody) === ['jobId'], 'refresh response only jobId');
	$jobId = $refreshBody['jobId'];
	check(preg_match('/^[0-9a-f]{32}$/D', $jobId) === 1, 'job id format');
	$calls = readCalls($fixturePath);
	check(count($calls) === 2, 'all feeds actualized individually');
	check($calls[0]['method'] === 'actualizeFeedsAndCommit' && $calls[0]['feedId'] === 1, 'first feed actualized');
	check($calls[1]['method'] === 'actualizeFeedsAndCommit' && $calls[1]['feedId'] === 2, 'second feed actualized');
	$jobFile = $dataPath . '/extensions-data/Otium/jobs/' . $jobId . '.json';
	check(is_file($jobFile), 'job record stored under jobs directory');
	$jobRecord = json_decode((string) file_get_contents($jobFile), true);
	check(($jobRecord['owner'] ?? null) === 'alice', 'job owner stored');
	check(($jobRecord['status'] ?? null) === 'completed', 'job completed');
	check(($jobRecord['failures'] ?? null) === [], 'job failures empty');

	$jobStatus = httpRequest('GET', $api . '/refresh/' . $jobId, null, $aliceAuth);
	check($jobStatus['status'] === 200, 'job status');
	securityHeaders($jobStatus);
	check(jsonBody($jobStatus) === [
		'jobId' => $jobId,
		'status' => 'completed',
		'failures' => [],
	], 'job status payload');
	checkProblem(httpRequest('GET', $api . '/refresh/' . $jobId, null, $bobAuth), 404, 'notFound');
	checkProblem(httpRequest('GET', $api . '/refresh/' . str_repeat('a', 32), null, $aliceAuth), 404, 'notFound');
	checkProblem(httpRequest('GET', $api . '/refresh/not-a-job', null, $aliceAuth), 404, 'notFound');

	resetCalls($fixturePath);
	$selectedBody = json_encode([
		'sourceIds' => [$betaSource, 'src_' . str_repeat('0', 32)],
	], JSON_THROW_ON_ERROR);
	$selectedRefresh = httpRequest('POST', $api . '/refresh', $selectedBody, array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($selectedRefresh['status'] === 202, 'selected refresh accepted');
	$selectedJobId = jsonBody($selectedRefresh)['jobId'];
	check($selectedJobId !== $jobId, 'refresh creates new job id');
	$calls = readCalls($fixturePath);
	check(count($calls) === 1 && $calls[0]['method'] === 'actualizeFeedsAndCommit', 'selected feed actualized');
	check($calls[0]['feedId'] === 2, 'selected feed id mapped');

	resetCalls($fixturePath);
	$emptySelection = httpRequest('POST', $api . '/refresh', '{"sourceIds":[]}', array_merge($aliceAuth, [
		'Content-Type: application/json',
	]));
	check($emptySelection['status'] === 202, 'empty selection accepted');
	check(readCalls($fixturePath) === [], 'empty selection actualizes nothing');

	resetCalls($fixturePath);
	$unknownSelection = httpRequest(
		'POST',
		$api . '/refresh',
		json_encode(['sourceIds' => [$bobSource]], JSON_THROW_ON_ERROR),
		array_merge($aliceAuth, ['Content-Type: application/json']),
	);
	check($unknownSelection['status'] === 202, 'foreign source selection accepted');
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
} finally {
	stopPhpServer($server);
	removeDirectory($dataPath);
	removeDirectory($fixturePath);
}
