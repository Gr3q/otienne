<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';
require_once __DIR__ . '/FreshRSSFixture.php';

withFreshRSSFixture([], static function (array $fixture): void {
	$base = $fixture['base'];
	$tokenUrl = $base . '/api/misc.php/ClientAuth/token';
	$userinfoUrl = $base . '/api/misc.php/ClientAuth/userinfo';
	$revokeUrl = $base . '/api/misc.php/ClientAuth/revoke';
	loginFreshRSS($fixture);

	$tokenGet = httpRequest('GET', $tokenUrl);
	checkJsonError($tokenGet, 405, 'unsupported', 'token endpoint GET');
	checkHeader($tokenGet, 'Allow', 'POST', 'token endpoint GET Allow');
	checkJsonError(freshTokenRequest($fixture, []), 400, 'invalid_request', 'token endpoint empty body');
	checkJsonError(
		freshTokenRequest($fixture, ['client_id' => TEST_CLIENT_ID]),
		400,
		'invalid_request',
		'token endpoint missing grant_type',
	);
	checkJsonError(
		freshTokenRequest($fixture, ['grant_type' => 'authorization_code']),
		400,
		'invalid_request',
		'token endpoint missing client_id',
	);
	checkJsonError(
		freshTokenRequest($fixture, ['grant_type' => 'authorization_code', 'client_id' => 'unknown']),
		400,
		'invalid_client',
		'token endpoint unknown client',
	);
	checkJsonError(
		freshTokenRequest($fixture, ['grant_type' => 'password', 'client_id' => TEST_CLIENT_ID]),
		400,
		'unsupported_grant_type',
		'token endpoint unsupported grant',
	);
	checkJsonError(
		freshTokenRequest($fixture, ['grant_type' => 'password', 'client_id' => 'unknown']),
		400,
		'invalid_client',
		'token endpoint checks client before grant',
	);

	$baseAuthCode = [
		'grant_type' => 'authorization_code',
		'client_id' => TEST_CLIENT_ID,
	];
	foreach ([
		'missing code' => [],
		'missing redirect_uri' => ['code' => str_repeat('a', 43)],
		'missing code_verifier' => ['code' => str_repeat('a', 43), 'redirect_uri' => TEST_REDIRECT_URI],
	] as $label => $extra) {
		checkJsonError(
			freshTokenRequest($fixture, $baseAuthCode + $extra),
			400,
			'invalid_request',
			"authorization_code {$label}",
		);
	}
	checkJsonError(
		freshTokenRequest($fixture, $baseAuthCode + [
			'code' => str_repeat('a', 43),
			'redirect_uri' => 'calmcolumn://auth/callback',
			'code_verifier' => str_repeat('b', 43),
		]),
		400,
		'invalid_request',
		'authorization_code unregistered redirect',
	);
	checkJsonError(
		freshTokenRequest($fixture, $baseAuthCode + [
			'code' => str_repeat('a', 43),
			'redirect_uri' => TEST_REDIRECT_URI,
			'code_verifier' => str_repeat('b', 43),
		]),
		400,
		'invalid_grant',
		'authorization_code unknown code',
	);
	checkJsonError(
		freshTokenRequest($fixture, $baseAuthCode + [
			'code' => 'too-short',
			'redirect_uri' => TEST_REDIRECT_URI,
			'code_verifier' => str_repeat('b', 43),
		]),
		400,
		'invalid_grant',
		'authorization_code malformed code',
	);

	checkJsonError(
		freshTokenRequest($fixture, ['grant_type' => 'refresh_token', 'client_id' => TEST_CLIENT_ID]),
		400,
		'invalid_request',
		'refresh token missing refresh_token',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'refresh_token',
			'client_id' => TEST_CLIENT_ID,
			'refresh_token' => str_repeat('a', 43),
		]),
		400,
		'invalid_grant',
		'refresh token unknown token',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'refresh_token',
			'client_id' => TEST_CLIENT_ID,
			'refresh_token' => 'too-short',
		]),
		400,
		'invalid_grant',
		'refresh token malformed token',
	);

	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'urn:freshrss:client-auth:none',
			'client_id' => TEST_CLIENT_ID,
		]),
		409,
		'auth_options_changed',
		'none grant rejected for form auth',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'urn:freshrss:client-auth:oidc',
			'client_id' => TEST_CLIENT_ID,
		]),
		409,
		'auth_options_changed',
		'oidc grant rejected for form auth',
	);

	$oversizedToken = httpRequest(
		'POST',
		$tokenUrl,
		'grant_type=authorization_code&client_id=' . str_repeat('a', 66_000),
		['Content-Type: application/x-www-form-urlencoded'],
	);
	checkJsonError($oversizedToken, 413, 'internal', 'token endpoint oversized body');
	checkJsonError(
		httpRequest(
			'POST',
			$tokenUrl,
			'grant_type=authorization_code&client_id=' . TEST_CLIENT_ID,
			['Content-Type: application/json'],
		),
		400,
		'invalid_request',
		'token endpoint rejects non-form Content-Type',
	);
	checkJsonError(
		httpRequest(
			'POST',
			$tokenUrl,
			'grant_type=password&client_id=' . TEST_CLIENT_ID,
			['Content-Type: application/x-www-form-urlencoded; charset=UTF-8'],
		),
		400,
		'unsupported_grant_type',
		'token endpoint accepts form Content-Type parameters',
	);

	$pkce = freshPkcePair();
	$issueCode = static function (string $redirectUri = TEST_REDIRECT_URI, string $clientId = TEST_CLIENT_ID) use ($fixture, $pkce): array {
		return issueFreshAuthorizationCode(
			$fixture,
			$pkce['verifier'],
			$pkce['challenge'],
			freshState(),
			$redirectUri,
			$clientId,
		);
	};

	$issued = $issueCode();
	$verifierFields = [
		'grant_type' => 'authorization_code',
		'client_id' => TEST_CLIENT_ID,
		'code' => $issued['code'],
		'redirect_uri' => TEST_REDIRECT_URI,
		'code_verifier' => $pkce['verifier'],
	];
	$wrongVerifierFields = $verifierFields;
	$wrongVerifierFields['code_verifier'] = str_repeat('c', 43);
	checkJsonError(
		freshTokenRequest($fixture, $wrongVerifierFields),
		400,
		'invalid_grant',
		'authorization_code wrong verifier',
	);
	checkJsonError(
		freshTokenRequest($fixture, $verifierFields),
		400,
		'invalid_grant',
		'authorization_code consumed after wrong verifier',
	);

	$wrongRedirectIssued = $issueCode();
	$wrongRedirectFields = [
		'grant_type' => 'authorization_code',
		'client_id' => TEST_CLIENT_ID,
		'code' => $wrongRedirectIssued['code'],
		'redirect_uri' => TEST_ALT_REDIRECT_URI,
		'code_verifier' => $pkce['verifier'],
	];
	checkJsonError(
		freshTokenRequest($fixture, $wrongRedirectFields),
		400,
		'invalid_grant',
		'authorization_code wrong registered redirect',
	);
	$wrongRedirectFields['redirect_uri'] = TEST_REDIRECT_URI;
	checkJsonError(
		freshTokenRequest($fixture, $wrongRedirectFields),
		400,
		'invalid_grant',
		'authorization_code consumed after wrong redirect',
	);

	$sharedIssued = $issueCode(TEST_SHARED_REDIRECT_URI);
	$wrongClientFields = [
		'grant_type' => 'authorization_code',
		'client_id' => TEST_SECOND_CLIENT_ID,
		'code' => $sharedIssued['code'],
		'redirect_uri' => TEST_SHARED_REDIRECT_URI,
		'code_verifier' => $pkce['verifier'],
	];
	checkJsonError(
		freshTokenRequest($fixture, $wrongClientFields),
		400,
		'invalid_grant',
		'authorization_code wrong client',
	);
	$wrongClientFields['client_id'] = TEST_CLIENT_ID;
	checkJsonError(
		freshTokenRequest($fixture, $wrongClientFields),
		400,
		'invalid_grant',
		'authorization_code consumed after wrong client',
	);

	$successIssued = $issueCode();
	$successFields = [
		'grant_type' => 'authorization_code',
		'client_id' => TEST_CLIENT_ID,
		'code' => $successIssued['code'],
		'redirect_uri' => TEST_REDIRECT_URI,
		'code_verifier' => $pkce['verifier'],
		'scope' => 'ignored',
	];
	$tokens = checkTokenResponse(freshTokenRequest($fixture, $successFields), 'authorization_code success');
	checkJsonError(
		freshTokenRequest($fixture, $successFields),
		400,
		'invalid_grant',
		'authorization_code single-use replay',
	);

	$wrongClientRefresh = freshTokenRequest($fixture, [
		'grant_type' => 'refresh_token',
		'client_id' => TEST_SECOND_CLIENT_ID,
		'refresh_token' => $tokens['refresh_token'],
	]);
	checkJsonError($wrongClientRefresh, 400, 'invalid_grant', 'refresh wrong client');
	$rotated = checkTokenResponse(
		freshTokenRequest($fixture, [
			'grant_type' => 'refresh_token',
			'client_id' => TEST_CLIENT_ID,
			'refresh_token' => $tokens['refresh_token'],
		]),
		'refresh after wrong client',
	);
	check($rotated['access_token'] !== $tokens['access_token'], 'refresh rotates access token');
	check($rotated['refresh_token'] !== $tokens['refresh_token'], 'refresh rotates refresh token');
	checkJsonError(
		freshUserinfoRequest($fixture, $tokens['access_token']),
		401,
		'session_expired',
		'old access after rotation',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'refresh_token',
			'client_id' => TEST_CLIENT_ID,
			'refresh_token' => $tokens['refresh_token'],
		]),
		400,
		'invalid_grant',
		'old refresh after rotation',
	);
	checkUserinfoResponse(
		freshUserinfoRequest($fixture, $rotated['access_token']),
		FRESHRSS_USERNAME,
		'userinfo with valid bearer',
	);
	$missingBearer = freshUserinfoRequest($fixture, null);
	checkJsonError($missingBearer, 401, 'session_expired', 'userinfo missing bearer');
	checkHeader($missingBearer, 'WWW-Authenticate', 'Bearer', 'userinfo missing bearer challenge');
	$malformedBearer = httpRequest(
		'GET',
		$userinfoUrl,
		null,
		['Authorization: Basic ' . $rotated['access_token']],
	);
	checkJsonError($malformedBearer, 401, 'session_expired', 'userinfo non-bearer authorization');
	checkHeader($malformedBearer, 'WWW-Authenticate', 'Bearer', 'userinfo non-bearer challenge');
	$invalidBearer = httpRequest(
		'GET',
		$userinfoUrl,
		null,
		['Authorization: Bearer bad.token'],
	);
	checkJsonError($invalidBearer, 401, 'session_expired', 'userinfo URL-invalid bearer');
	checkHeader($invalidBearer, 'WWW-Authenticate', 'Bearer', 'userinfo URL-invalid bearer challenge');
	$unknownBearer = freshUserinfoRequest($fixture, str_repeat('a', 43));
	checkJsonError($unknownBearer, 401, 'session_expired', 'userinfo unknown bearer');
	checkHeader($unknownBearer, 'WWW-Authenticate', 'Bearer', 'userinfo unknown bearer challenge');
	$userinfoPost = httpRequest('POST', $userinfoUrl);
	checkJsonError($userinfoPost, 405, 'unsupported', 'userinfo endpoint POST');
	checkHeader($userinfoPost, 'Allow', 'GET', 'userinfo endpoint POST Allow');

	checkEmptySuccessResponse(
		freshRevokeBearer($fixture, $rotated['access_token']),
		'bearer revocation',
	);
	checkJsonError(
		freshUserinfoRequest($fixture, $rotated['access_token']),
		401,
		'session_expired',
		'access invalid after bearer revocation',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'refresh_token',
			'client_id' => TEST_CLIENT_ID,
			'refresh_token' => $rotated['refresh_token'],
		]),
		400,
		'invalid_grant',
		'refresh invalid after bearer revocation',
	);
	checkEmptySuccessResponse(
		freshRevokeBearer($fixture, $rotated['access_token']),
		'repeated bearer revocation',
	);

	$formIssued = $issueCode();
	$formTokens = checkTokenResponse(
		freshTokenRequest($fixture, [
			'grant_type' => 'authorization_code',
			'client_id' => TEST_CLIENT_ID,
			'code' => $formIssued['code'],
			'redirect_uri' => TEST_REDIRECT_URI,
			'code_verifier' => $pkce['verifier'],
		]),
		'authorization_code for form revocation',
	);
	checkEmptySuccessResponse(
		freshRevokeFormToken($fixture, $formTokens['refresh_token']),
		'form refresh token revocation',
	);
	checkJsonError(
		freshUserinfoRequest($fixture, $formTokens['access_token']),
		401,
		'session_expired',
		'access invalid after form refresh revocation',
	);
	checkJsonError(
		freshTokenRequest($fixture, [
			'grant_type' => 'refresh_token',
			'client_id' => TEST_CLIENT_ID,
			'refresh_token' => $formTokens['refresh_token'],
		]),
		400,
		'invalid_grant',
		'refresh invalid after form refresh revocation',
	);
	checkEmptySuccessResponse(
		freshRevokeFormToken($fixture, $formTokens['refresh_token']),
		'repeated form refresh revocation',
	);

	$unknownToken = str_repeat('u', 43);
	checkEmptySuccessResponse(freshRevokeFormToken($fixture, $unknownToken), 'revoke unknown form token');
	checkEmptySuccessResponse(
		formPost($revokeUrl, ['token' => 'short', 'token_type_hint' => 'refresh_token']),
		'revoke malformed form token with ignored hint',
	);
	checkEmptySuccessResponse(freshRevokeFormToken($fixture, 'short'), 'revoke malformed form token');
	checkEmptySuccessResponse(freshRevokeBearer($fixture, $unknownToken), 'revoke unknown bearer token');
	checkEmptySuccessResponse(
		httpRequest('POST', $revokeUrl, '', ['Authorization: Bearer bad.token']),
		'revoke URL-invalid bearer token',
	);
	checkEmptySuccessResponse(
		httpRequest('POST', $revokeUrl, '', ['Authorization: Bearer !!!']),
		'revoke malformed bearer token',
	);
	checkJsonError(
		httpRequest('POST', $revokeUrl, '', ['Authorization: Bearer']),
		400,
		'invalid_request',
		'revoke bearer without token falls back to form request',
	);
	checkJsonError(
		httpRequest('POST', $revokeUrl, '', ['Content-Type: application/x-www-form-urlencoded']),
		400,
		'invalid_request',
		'revoke missing token',
	);
	checkJsonError(
		formPost($revokeUrl, ['token' => '']),
		400,
		'invalid_request',
		'revoke empty form token',
	);
	checkJsonError(
		httpRequest(
			'POST',
			$revokeUrl,
			'token=' . $unknownToken,
			['Content-Type: application/json'],
		),
		400,
		'invalid_request',
		'revoke rejects non-form Content-Type',
	);
	$revokeGet = httpRequest('GET', $revokeUrl);
	checkJsonError($revokeGet, 405, 'unsupported', 'revoke endpoint GET');
	checkHeader($revokeGet, 'Allow', 'POST', 'revoke endpoint GET Allow');
});

echo "ClientAuth token protocol integration passed.\n";
