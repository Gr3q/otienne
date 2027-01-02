<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';
require_once __DIR__ . '/FreshRSSFixture.php';

withFreshRSSFixture(['apiEnabled' => false], static function (array $fixture): void {
	$metadata = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=ClientAuth&action=metadata');
	checkPlainResponse($metadata, 503, 'Service Unavailable!', 'ClientAuth metadata with API access disabled');
});

withFreshRSSFixture([
	'copyExtensions' => ['CalmColumn'],
	'extensionsEnabled' => ['CalmColumn' => true],
], static function (array $fixture): void {
	$clientAuth = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=ClientAuth&action=metadata');
	checkPlainResponse($clientAuth, 404, 'Not Found!', 'ClientAuth metadata when extension is not enabled');
	$calmcolumn = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=CalmColumn&action=metadata');
	$calmcolumnMetadata = checkJsonResponse($calmcolumn, 200, 'CalmColumn metadata with ClientAuth absent');
	check(($calmcolumnMetadata['protocol'] ?? null) === 1, 'CalmColumn metadata remains reachable');
});

withFreshRSSFixture([
	'copyExtensions' => ['CalmColumn'],
	'extensionsEnabled' => ['ClientAuth' => true, 'CalmColumn' => true],
], static function (array $fixture): void {
	$clientAuth = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=ClientAuth&action=metadata');
	checkPlainResponse($clientAuth, 501, 'Not Implemented!', 'ClientAuth metadata when extension directory is missing');
	$calmcolumn = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=CalmColumn&action=metadata');
	$calmcolumnMetadata = checkJsonResponse($calmcolumn, 200, 'CalmColumn metadata with ClientAuth directory absent');
	check(($calmcolumnMetadata['implemented'] ?? null) === false, 'CalmColumn metadata remains reachable');
});

echo "ClientAuth installation integration passed.\n";
