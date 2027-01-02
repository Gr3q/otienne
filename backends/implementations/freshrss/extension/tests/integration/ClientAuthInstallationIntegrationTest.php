<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';
require_once __DIR__ . '/FreshRSSFixture.php';

withFreshRSSFixture(['apiEnabled' => false], static function (array $fixture): void {
	$missingExtension = httpRequest('GET', $fixture['base'] . '/api/misc.php');
	checkPlainResponse($missingExtension, 400, 'Bad Request!', 'FreshRSS API missing extension name');
	$metadata = httpRequest('GET', $fixture['base'] . '/api/misc.php/ClientAuth/metadata');
	checkPlainResponse($metadata, 503, 'Service Unavailable!', 'ClientAuth metadata with API access disabled');
});

withFreshRSSFixture([
	'copyExtensions' => ['CalmColumn'],
	'extensionsEnabled' => ['CalmColumn' => true],
], static function (array $fixture): void {
	$clientAuth = httpRequest('GET', $fixture['base'] . '/api/misc.php/ClientAuth/metadata');
	checkPlainResponse($clientAuth, 404, 'Not Found!', 'ClientAuth metadata when extension is not enabled');
	$calmcolumn = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=CalmColumn&action=metadata');
	$calmcolumnMetadata = checkJsonResponse($calmcolumn, 200, 'CalmColumn metadata with ClientAuth absent');
	check(($calmcolumnMetadata['protocol'] ?? null) === 1, 'CalmColumn metadata remains reachable');
});

withFreshRSSFixture([
	'copyExtensions' => ['CalmColumn'],
	'extensionsEnabled' => ['ClientAuth' => true, 'CalmColumn' => true],
], static function (array $fixture): void {
	$clientAuth = httpRequest('GET', $fixture['base'] . '/api/misc.php/ClientAuth/metadata');
	checkPlainResponse($clientAuth, 501, 'Not Implemented!', 'ClientAuth metadata when extension directory is missing');
	$calmcolumn = httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=CalmColumn&action=metadata');
	$calmcolumnMetadata = checkJsonResponse($calmcolumn, 200, 'CalmColumn metadata with ClientAuth directory absent');
	check(($calmcolumnMetadata['implemented'] ?? null) === false, 'CalmColumn metadata remains reachable');
});

withFreshRSSFixture(['clients' => '{invalid'], static function (array $fixture): void {
	$base = $fixture['base'];
	$metadata = checkJsonResponse(
		httpRequest('GET', $base . '/api/misc.php/ClientAuth/metadata'),
		200,
		'ClientAuth metadata with malformed client configuration',
	);
	check(($metadata['protocol'] ?? null) === 3, 'metadata works despite malformed client configuration');
	$userinfo = freshUserinfoRequest($fixture, null);
	checkJsonError($userinfo, 401, 'session_expired', 'userinfo works despite malformed client configuration');
	checkHeader($userinfo, 'WWW-Authenticate', 'Bearer', 'userinfo challenge with malformed client configuration');
	checkEmptySuccessResponse(
		freshRevokeBearer($fixture, 'not-a-valid-token'),
		'revoke works despite malformed client configuration',
	);
	checkJsonError(
		freshTokenRequest($fixture, []),
		400,
		'invalid_request',
		'token missing fields fails before reading malformed client configuration',
	);
	checkJsonError(
		freshTokenRequest($fixture, ['grant_type' => 'authorization_code', 'client_id' => TEST_CLIENT_ID]),
		500,
		'internal',
		'token client lookup reports malformed client configuration',
	);
});

echo "ClientAuth installation integration passed.\n";
