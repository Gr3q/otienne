<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';
require_once __DIR__ . '/FreshRSSFixture.php';

withFreshRSSFixture([], static function (array $fixture): void {
	$base = $fixture['base'];
	$apiBase = $base . '/api/misc.php?ext=ClientAuth&action=';

	$metadataResponse = httpRequest('GET', $apiBase . 'metadata');
	$metadata = checkJsonResponse($metadataResponse, 200, 'ClientAuth metadata');
	$metadataKeys = array_keys($metadata);
	sort($metadataKeys);
	check(
		$metadataKeys === ['auth_type', 'extension_version', 'fresh_rss_version', 'grant_types', 'oidc', 'protocol'],
		'ClientAuth metadata exposes exact fields',
	);
	check($metadata['protocol'] === 2, 'ClientAuth metadata protocol');
	check(
		is_string($metadata['extension_version'])
			&& preg_match('/^\d+\.\d+\.\d+$/', $metadata['extension_version']) === 1,
		'ClientAuth metadata extension version',
	);
	check($metadata['fresh_rss_version'] === '1.31.0', 'ClientAuth metadata FreshRSS version');
	check($metadata['auth_type'] === 'form', 'ClientAuth metadata auth type');
	check(
		$metadata['grant_types'] === [
			'authorization_code',
			'refresh_token',
			'urn:freshrss:client-auth:oidc',
			'urn:freshrss:client-auth:none',
		],
		'ClientAuth metadata grant types',
	);
	check(array_key_exists('oidc', $metadata) && $metadata['oidc'] === null, 'ClientAuth metadata OIDC absent');

	$unknownAction = httpRequest('GET', $apiBase . 'unknown');
	checkJsonError($unknownAction, 404, 'unsupported', 'unknown ClientAuth action');

	$calmcolumnMetadataResponse = httpRequest('GET', $base . '/api/misc.php?ext=CalmColumn&action=metadata');
	$calmcolumnMetadata = checkJsonResponse($calmcolumnMetadataResponse, 200, 'CalmColumn metadata');
	$calmcolumnKeys = array_keys($calmcolumnMetadata);
	sort($calmcolumnKeys);
	check(
		$calmcolumnKeys === ['capabilities', 'extension_version', 'implemented', 'protocol'],
		'CalmColumn metadata exposes exact fields',
	);
	check(
		$calmcolumnMetadata === [
			'protocol' => 1,
			'extension_version' => '0.3.0',
			'implemented' => true,
			'capabilities' => ['deltaSync', 'readerViews', 'sparseFields'],
		],
		'CalmColumn metadata shape',
	);

	$unauthenticatedUserinfo = freshUserinfoRequest($fixture, null);
	checkJsonError($unauthenticatedUserinfo, 401, 'session_expired', 'unauthenticated userinfo');

	loginFreshRSS($fixture);

	$pkce = freshPkcePair();
	$state = freshState();
	$params = freshAuthorizationParams($state, $pkce['challenge']);
	$approval = freshApprovalFields($fixture, $params);
	check(str_contains($approval['response']['body'], 'Authorize CalmColumn'), 'approval page names client');
	check(str_contains($approval['response']['body'], FRESHRSS_USERNAME), 'approval page names FreshRSS user');
	check($approval['fields']['client_id'] === TEST_CLIENT_ID, 'approval form keeps client ID');
	check($approval['fields']['redirect_uri'] === TEST_REDIRECT_URI, 'approval form keeps redirect URI');
	check($approval['fields']['state'] === $state, 'approval form keeps state');
	check($approval['fields']['code_challenge'] === $pkce['challenge'], 'approval form keeps PKCE challenge');
	check($approval['fields']['code_challenge_method'] === 'S256', 'approval form keeps PKCE method');

	$approveFields = $approval['fields'];
	$approveFields['decision'] = 'approve';
	$approved = formPost($base . '/i/?c=ClientAuth&a=authorize', $approveFields, [], $fixture['cookieFile']);
	$approvedLocation = checkRedirectResponse($approved, 'approval approval');
	check(str_starts_with($approvedLocation, TEST_REDIRECT_URI . '?'), 'approval returns to registered redirect URI');
	$approvedParams = queryParams($approvedLocation);
	$code = $approvedParams['code'] ?? null;
	check(is_string($code) && $code !== '', 'approval issues authorization code');
	check(($approvedParams['state'] ?? null) === $state, 'approval keeps state');

	$tokenFields = [
		'grant_type' => 'authorization_code',
		'client_id' => TEST_CLIENT_ID,
		'code' => $code,
		'redirect_uri' => TEST_REDIRECT_URI,
		'code_verifier' => $pkce['verifier'],
	];
	$tokenResponse = freshTokenRequest($fixture, $tokenFields);
	$tokens = checkTokenResponse($tokenResponse, 'authorization code exchange');

	$replay = freshTokenRequest($fixture, $tokenFields);
	checkJsonError($replay, 401, 'invalid_grant', 'authorization code replay');

	$userinfo = freshUserinfoRequest($fixture, $tokens['access_token']);
	checkUserinfoResponse($userinfo, FRESHRSS_USERNAME, 'userinfo');

	$refreshResponse = freshTokenRequest($fixture, [
		'grant_type' => 'refresh_token',
		'client_id' => TEST_CLIENT_ID,
		'refresh_token' => $tokens['refresh_token'],
	]);
	$rotated = checkTokenResponse($refreshResponse, 'refresh rotation');
	check($rotated['access_token'] !== $tokens['access_token'], 'refresh rotates access token');
	check($rotated['refresh_token'] !== $tokens['refresh_token'], 'refresh rotates refresh token');

	$oldAccess = freshUserinfoRequest($fixture, $tokens['access_token']);
	checkJsonError($oldAccess, 401, 'session_expired', 'old access token after rotation');
	$oldRefresh = freshTokenRequest($fixture, [
		'grant_type' => 'refresh_token',
		'client_id' => TEST_CLIENT_ID,
		'refresh_token' => $tokens['refresh_token'],
	]);
	checkJsonError($oldRefresh, 401, 'invalid_grant', 'old refresh token after rotation');
	$newUserinfo = freshUserinfoRequest($fixture, $rotated['access_token']);
	checkUserinfoResponse($newUserinfo, FRESHRSS_USERNAME, 'rotated access token userinfo');

	$revoke = freshRevokeBearer($fixture, $rotated['access_token']);
	checkNoContentResponse($revoke, 'bearer revocation');
	$revokedAccess = freshUserinfoRequest($fixture, $rotated['access_token']);
	checkJsonError($revokedAccess, 401, 'session_expired', 'revoked access token userinfo');
	$revokedRefresh = freshTokenRequest($fixture, [
		'grant_type' => 'refresh_token',
		'client_id' => TEST_CLIENT_ID,
		'refresh_token' => $rotated['refresh_token'],
	]);
	checkJsonError($revokedRefresh, 401, 'invalid_grant', 'revoked refresh token refresh');
});

echo "FreshRSS extension integration passed.\n";
