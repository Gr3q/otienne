<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';
require_once __DIR__ . '/FreshRSSFixture.php';

withFreshRSSFixture(['apiEnabled' => false], static function (array $fixture): void {
	$metadata = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=ClientAuth&action=metadata');
	checkPlainResponse($metadata, 503, 'Service Unavailable!', 'ClientAuth metadata with API access disabled');
});

withFreshRSSFixture([
	'copyExtensions' => ['Otium'],
	'extensionsEnabled' => ['Otium' => true],
], static function (array $fixture): void {
	$clientAuth = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=ClientAuth&action=metadata');
	checkPlainResponse($clientAuth, 404, 'Not Found!', 'ClientAuth metadata when extension is not enabled');
	$otium = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=Otium&action=metadata');
	$otiumMetadata = checkJsonResponse($otium, 200, 'Otium metadata with ClientAuth absent');
	check(($otiumMetadata['protocol'] ?? null) === 1, 'Otium metadata remains reachable');
});

withFreshRSSFixture([
	'copyExtensions' => ['Otium'],
	'extensionsEnabled' => ['ClientAuth' => true, 'Otium' => true],
], static function (array $fixture): void {
	$clientAuth = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=ClientAuth&action=metadata');
	checkPlainResponse($clientAuth, 501, 'Not Implemented!', 'ClientAuth metadata when extension directory is missing');
	$otium = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=Otium&action=metadata');
	$otiumMetadata = checkJsonResponse($otium, 200, 'Otium metadata with ClientAuth directory absent');
	check(($otiumMetadata['implemented'] ?? null) === false, 'Otium metadata remains reachable');
});

echo "ClientAuth installation integration passed.\n";
