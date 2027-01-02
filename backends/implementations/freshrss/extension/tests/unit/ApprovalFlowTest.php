<?php
declare(strict_types=1);

require_once __DIR__ . '/bootstrap.php';

use FreshRssClientAuth\Store;

putenv('CLIENT_AUTH_CLIENTS=' . TEST_CLIENT_AUTH_CLIENTS);

$approvalServer = startPhpServer(
	__DIR__ . '/../fixtures/approval-router.php',
	[
		'CLIENT_AUTH_CLIENTS' => TEST_CLIENT_AUTH_CLIENTS,
		'CALMCOLUMN_TEST_DATA_PATH' => DATA_PATH,
	],
);
try {
	$approvalVerifier = str_repeat('b', 43);
	$approvalState = str_repeat('s', 16);
	$authorizeParams = [
		'c' => 'ClientAuth',
		'a' => 'authorize',
		'response_type' => 'code',
		'client_id' => TEST_CLIENT_ID,
		'redirect_uri' => TEST_REDIRECT_URI,
		'state' => $approvalState,
		'code_challenge' => Store::challenge($approvalVerifier),
		'code_challenge_method' => 'S256',
	];
	$authorizeUrl = $approvalServer['base'] . '/?' . http_build_query($authorizeParams, '', '&', PHP_QUERY_RFC3986);

	$unauthorized = httpRequest('GET', $authorizeUrl);
	check($unauthorized['status'] === 302, 'authorize without session forwards');
	$forwardLocation = (string) ($unauthorized['headers']['location'] ?? '');
	$forwardParams = queryParams($forwardLocation);
	check(($forwardParams['c'] ?? '') === 'auth' && ($forwardParams['a'] ?? '') === 'login', 'authorize forwards to login');
	$original = json_decode(
		base64_decode((string) ($forwardParams['original_request'] ?? ''), true) ?: '[]',
		true,
		16,
		JSON_THROW_ON_ERROR,
	);
	check(
		is_array($original)
			&& ($original['c'] ?? '') === 'ClientAuth'
			&& ($original['a'] ?? '') === 'authorize'
			&& ($original['params']['client_id'] ?? '') === TEST_CLIENT_ID,
		'authorize login preserves original request',
	);

	$approval = httpRequest('GET', $authorizeUrl, null, ['Cookie: calmcolumn_test_auth=1']);
	check($approval['status'] === 200, 'authorize page renders');
	check(str_contains($approval['body'], 'Authorize CalmColumn'), 'approval names client');
	check(str_contains($approval['body'], 'action="./?c=ClientAuth&amp;a=authorize"'), 'approval form action escaped once');
	check(!str_contains($approval['body'], '&amp;amp;'), 'approval form action not double escaped');
	check(str_contains($approval['body'], 'value="test-csrf-token"'), 'approval carries CSRF token');

	$postFields = $authorizeParams;
	unset($postFields['c'], $postFields['a']);
	$postUrl = $approvalServer['base'] . '/?c=ClientAuth&a=authorize';
	$postHeaders = [
		'Content-Type: application/x-www-form-urlencoded',
		'Cookie: calmcolumn_test_auth=1',
	];

	$missingCsrf = httpRequest('POST', $postUrl, http_build_query($postFields + ['decision' => 'approve']), $postHeaders);
	check($missingCsrf['status'] === 403, 'approval requires CSRF token');

	$wrongCsrf = httpRequest(
		'POST',
		$postUrl,
		http_build_query($postFields + ['_csrf' => 'wrong', 'decision' => 'approve']),
		$postHeaders,
	);
	check($wrongCsrf['status'] === 403, 'approval rejects wrong CSRF token');

	$denied = httpRequest(
		'POST',
		$postUrl,
		http_build_query($postFields + ['_csrf' => 'test-csrf-token', 'decision' => 'deny']),
		$postHeaders,
	);
	check($denied['status'] === 302, 'approval denial redirects');
	check($denied['body'] === '', 'approval denial has no HTML body');
	$deniedLocation = (string) ($denied['headers']['location'] ?? '');
	check(str_starts_with($deniedLocation, TEST_REDIRECT_URI . '?'), 'approval denial returns to client');
	$deniedParams = queryParams($deniedLocation);
	check(($deniedParams['error'] ?? '') === 'access_denied', 'approval denial error');
	check(($deniedParams['state'] ?? '') === $approvalState, 'approval denial keeps state');

	$approved = httpRequest(
		'POST',
		$postUrl,
		http_build_query($postFields + ['_csrf' => 'test-csrf-token', 'decision' => 'approve']),
		$postHeaders,
	);
	check($approved['status'] === 302, 'approval redirects');
	check($approved['body'] === '', 'approval response has no HTML body');
	$approvedLocation = (string) ($approved['headers']['location'] ?? '');
	check(str_starts_with($approvedLocation, TEST_REDIRECT_URI . '?'), 'approval returns to client');
	$approvedParams = queryParams($approvedLocation);
	check(($approvedParams['state'] ?? '') === $approvalState, 'approval keeps state');
	$approvedCode = (string) ($approvedParams['code'] ?? '');
	check($approvedCode !== '', 'approval issues code');
	$approvedRecord = Store::consumeCode($approvedCode, $approvalVerifier, TEST_CLIENT_ID, TEST_REDIRECT_URI);
	check(is_array($approvedRecord) && ($approvedRecord['username'] ?? '') === 'alice', 'approval code exchanges');

	$badRedirectFields = $postFields;
	$badRedirectFields['redirect_uri'] = 'calmcolumn://auth/callback';
	$badRedirect = httpRequest(
		'POST',
		$postUrl,
		http_build_query($badRedirectFields + ['_csrf' => 'test-csrf-token', 'decision' => 'approve']),
		$postHeaders,
	);
	check($badRedirect['status'] === 400, 'approval rejects unregistered redirect');
	check($badRedirect['body'] === 'Bad Request!', 'approval plain error has no layout body');
} finally {
	stopPhpServer($approvalServer);
	putenv('CLIENT_AUTH_CLIENTS');
}
