<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';
require_once __DIR__ . '/FreshRSSFixture.php';

withFreshRSSFixture(['authType' => 'none'], static function (array $fixture): void {
	$base = $fixture['base'];

	$metadataResponse = httpRequest('GET', $base . '/api/misc.php?ext=ClientAuth&action=metadata');
	$metadata = checkJsonResponse($metadataResponse, 200, 'no-auth metadata');
	$metadataKeys = array_keys($metadata);
	sort($metadataKeys);
	check(
		$metadataKeys === ['auth_type', 'extension_version', 'fresh_rss_version', 'grant_types', 'oidc', 'protocol'],
		'no-auth metadata exposes exact fields',
	);
	check($metadata['protocol'] === 2, 'no-auth metadata protocol');
	check(
		is_string($metadata['extension_version'])
			&& preg_match('/^\d+\.\d+\.\d+$/', $metadata['extension_version']) === 1,
		'no-auth metadata extension version',
	);
	check($metadata['fresh_rss_version'] === '1.31.0', 'no-auth metadata FreshRSS version');
	check($metadata['auth_type'] === 'none', 'no-auth metadata auth type');
	check(
		$metadata['grant_types'] === [
			'authorization_code',
			'refresh_token',
			'urn:freshrss:client-auth:oidc',
			'urn:freshrss:client-auth:none',
		],
		'no-auth metadata grant types',
	);
	check(array_key_exists('oidc', $metadata) && $metadata['oidc'] === null, 'no-auth metadata OIDC absent');

	checkJsonError(
		freshTokenRequest($fixture, ['grant_type' => 'urn:freshrss:client-auth:none']),
		400,
		'invalid_request',
		'none grant missing client_id',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'urn:freshrss:client-auth:none',
			'client_id' => 'unknown',
		]),
		401,
		'invalid_client',
		'none grant unknown client',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'urn:freshrss:client-auth:oidc',
			'client_id' => TEST_CLIENT_ID,
		]),
		409,
		'auth_options_changed',
		'oidc grant rejected for no-auth mode',
	);

	$tokens = checkTokenResponse(
		freshTokenRequest($fixture, [
			'grant_type' => 'urn:freshrss:client-auth:none',
			'client_id' => TEST_CLIENT_ID,
		]),
		'none grant token issuance',
	);
	checkUserinfoResponse(
		freshUserinfoRequest($fixture, $tokens['access_token']),
		FRESHRSS_USERNAME,
		'none grant userinfo',
	);
	$rotated = checkTokenResponse(
		freshTokenRequest($fixture, [
			'grant_type' => 'refresh_token',
			'client_id' => TEST_CLIENT_ID,
			'refresh_token' => $tokens['refresh_token'],
		]),
		'none grant refresh rotation',
	);
	check($rotated['access_token'] !== $tokens['access_token'], 'none grant refresh rotates access token');
	check($rotated['refresh_token'] !== $tokens['refresh_token'], 'none grant refresh rotates refresh token');
	checkJsonError(
		freshUserinfoRequest($fixture, $tokens['access_token']),
		401,
		'session_expired',
		'none grant old access token after rotation',
	);
	checkUserinfoResponse(
		freshUserinfoRequest($fixture, $rotated['access_token']),
		FRESHRSS_USERNAME,
		'none grant rotated userinfo',
	);
});

echo "ClientAuth auth modes integration passed.\n";
