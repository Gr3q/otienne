<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';
require_once __DIR__ . '/FreshRSSFixture.php';

withFreshRSSFixture([], static function (array $fixture): void {
	$base = $fixture['base'];
	loginFreshRSS($fixture);

	$pkce = freshPkcePair();
	$state = freshState();

	$invalidRedirectCases = [
		'wrong response_type' => [['response_type' => 'token'], $state],
		'missing response_type' => [['response_type' => null], $state],
		'missing state' => [['state' => null], null],
		'empty state' => [['state' => ''], null],
		'short state' => [['state' => 'abc'], 'abc'],
		'long state' => [['state' => str_repeat('a', 129)], str_repeat('a', 129)],
		'missing PKCE challenge' => [['code_challenge' => null], $state],
		'short PKCE challenge' => [['code_challenge' => str_repeat('a', 42)], $state],
		'invalid PKCE challenge characters' => [['code_challenge' => str_repeat('a', 42) . '!'], $state],
		'missing PKCE method' => [['code_challenge_method' => null], $state],
		'plain PKCE method' => [['code_challenge_method' => 'plain'], $state],
	];
	foreach ($invalidRedirectCases as $label => [$overrides, $expectedState]) {
		$params = freshAuthorizationParams($state, $pkce['challenge'], $overrides);
		$response = httpRequest(
			'GET',
			freshAuthorizationUrl($base, $params),
			null,
			[],
			$fixture['cookieFile'],
		);
		$location = checkRedirectResponse($response, $label);
		check(str_starts_with($location, TEST_REDIRECT_URI . '?'), "{$label}: returns to registered redirect URI");
		$query = queryParams($location);
		check(($query['error'] ?? null) === 'invalid_request', "{$label}: error is invalid_request");
		if ($expectedState === null) {
			check(!array_key_exists('state', $query), "{$label}: omits empty state");
		} else {
			check(($query['state'] ?? null) === $expectedState, "{$label}: preserves state");
		}
	}

	$plainErrorCases = [
		'unregistered client' => ['client_id' => 'not-registered'],
		'missing client' => ['client_id' => null],
		'unregistered redirect' => ['redirect_uri' => 'calmcolumn://auth/callback'],
		'missing redirect' => ['redirect_uri' => null],
	];
	foreach ($plainErrorCases as $label => $overrides) {
		$response = httpRequest(
			'GET',
			freshAuthorizationUrl($base, freshAuthorizationParams($state, $pkce['challenge'], $overrides)),
			null,
			[],
			$fixture['cookieFile'],
		);
		checkPlainResponse($response, 400, 'Bad Request!', $label);
		check(($response['headers']['cache-control'] ?? '') === 'no-store', "{$label}: no-store plain error");
	}

	$trailingQueryResponse = httpRequest(
		'GET',
		freshAuthorizationUrl(
			$base,
			freshAuthorizationParams($state, $pkce['challenge'], [
				'redirect_uri' => TEST_TRAILING_QUERY_REDIRECT_URI,
				'response_type' => 'token',
			]),
		),
		null,
		[],
		$fixture['cookieFile'],
	);
	$trailingQueryLocation = checkRedirectResponse($trailingQueryResponse, 'trailing query redirect');
	check(
		str_starts_with($trailingQueryLocation, TEST_TRAILING_QUERY_REDIRECT_URI . 'error=invalid_request'),
		'approval does not add an extra separator after a trailing redirect query marker',
	);
	check(
		(queryParams($trailingQueryLocation)['state'] ?? null) === $state,
		'approval keeps state with trailing query redirect',
	);

	$approval = freshApprovalFields(
		$fixture,
		freshAuthorizationParams($state, $pkce['challenge']),
	);
	check(
		($approval['response']['headers']['cache-control'] ?? '') === 'no-store',
		'approval page is not cached',
	);
	check(str_contains($approval['response']['body'], 'Authorize CalmColumn'), 'approval page names client');
	check(str_contains($approval['response']['body'], FRESHRSS_USERNAME), 'approval page names FreshRSS user');
	check($approval['fields']['response_type'] === 'code', 'approval page keeps response type');
	check($approval['fields']['client_id'] === TEST_CLIENT_ID, 'approval page keeps client ID');
	check($approval['fields']['redirect_uri'] === TEST_REDIRECT_URI, 'approval page keeps redirect URI');
	check($approval['fields']['state'] === $state, 'approval page keeps state');
	check($approval['fields']['code_challenge'] === $pkce['challenge'], 'approval page keeps challenge');
	check($approval['fields']['code_challenge_method'] === 'S256', 'approval page keeps challenge method');

	$missingCsrfFields = $approval['fields'];
	unset($missingCsrfFields['_csrf']);
	$missingCsrfFields['decision'] = 'approve';
	$missingCsrf = formPost(
		$base . '/i/?c=ClientAuth&a=authorize',
		$missingCsrfFields,
		[],
		$fixture['cookieFile'],
	);
	$missingCsrfLocation = checkRedirectResponse($missingCsrf, 'approval missing CSRF', false);
	check(str_contains($missingCsrfLocation, 'c=error'), 'approval missing CSRF reaches FreshRSS error route');
	check(str_contains($missingCsrfLocation, 'code=403'), 'approval missing CSRF reports 403');
	$missingCsrfErrorPage = httpRequest(
		'GET',
		absoluteUrl($base, $missingCsrfLocation),
		null,
		[],
		$fixture['cookieFile'],
	);
	check($missingCsrfErrorPage['status'] === 403, 'approval missing CSRF error page is 403');

	$wrongCsrfFields = $approval['fields'];
	$wrongCsrfFields['_csrf'] = 'wrong-csrf-token';
	$wrongCsrfFields['decision'] = 'approve';
	$wrongCsrf = formPost(
		$base . '/i/?c=ClientAuth&a=authorize',
		$wrongCsrfFields,
		[],
		$fixture['cookieFile'],
	);
	$wrongCsrfLocation = checkRedirectResponse($wrongCsrf, 'approval wrong CSRF', false);
	check(str_contains($wrongCsrfLocation, 'c=error'), 'approval wrong CSRF reaches FreshRSS error route');
	check(str_contains($wrongCsrfLocation, 'code=403'), 'approval wrong CSRF reports 403');

	$denyApproval = freshApprovalFields(
		$fixture,
		freshAuthorizationParams($state, $pkce['challenge']),
	);
	$denyFields = $denyApproval['fields'];
	$denyFields['decision'] = 'deny';
	$denied = formPost(
		$base . '/i/?c=ClientAuth&a=authorize',
		$denyFields,
		[],
		$fixture['cookieFile'],
	);
	$deniedLocation = checkRedirectResponse($denied, 'approval denial');
	check(str_starts_with($deniedLocation, TEST_REDIRECT_URI . '?'), 'denial returns to redirect URI');
	$deniedQuery = queryParams($deniedLocation);
	check(($deniedQuery['error'] ?? null) === 'access_denied', 'denial error is access_denied');
	check(($deniedQuery['state'] ?? null) === $state, 'denial preserves state');
	check(!isset($deniedQuery['code']), 'denial omits authorization code');

	$badDecisionFields = $denyApproval['fields'];
	$badDecisionFields['decision'] = 'maybe';
	$badDecision = formPost(
		$base . '/i/?c=ClientAuth&a=authorize',
		$badDecisionFields,
		[],
		$fixture['cookieFile'],
	);
	checkPlainResponse($badDecision, 400, 'Bad Request!', 'approval with unknown decision');

	$badRedirectFields = $denyApproval['fields'];
	$badRedirectFields['redirect_uri'] = 'calmcolumn://auth/callback';
	$badRedirectFields['decision'] = 'approve';
	$badRedirect = formPost(
		$base . '/i/?c=ClientAuth&a=authorize',
		$badRedirectFields,
		[],
		$fixture['cookieFile'],
	);
	checkPlainResponse($badRedirect, 400, 'Bad Request!', 'approval with unregistered redirect');

	$approveApproval = freshApprovalFields(
		$fixture,
		freshAuthorizationParams($state, $pkce['challenge']),
	);
	$approveFields = $approveApproval['fields'];
	$approveFields['decision'] = 'approve';
	$approved = formPost(
		$base . '/i/?c=ClientAuth&a=authorize',
		$approveFields,
		[],
		$fixture['cookieFile'],
	);
	$approvedLocation = checkRedirectResponse($approved, 'approval approval');
	check(str_starts_with($approvedLocation, TEST_REDIRECT_URI . '?'), 'approval returns to redirect URI');
	$approvedQuery = queryParams($approvedLocation);
	check(($approvedQuery['state'] ?? null) === $state, 'approval preserves state');
	check(
		is_string($approvedQuery['code'] ?? null) && $approvedQuery['code'] !== '',
		'approval issues authorization code',
	);

	$queryRedirectParams = freshAuthorizationParams($state, $pkce['challenge'], [
		'redirect_uri' => TEST_QUERY_REDIRECT_URI,
	]);
	$queryApproval = freshApprovalFields($fixture, $queryRedirectParams);
	$queryDenyFields = $queryApproval['fields'];
	$queryDenyFields['decision'] = 'deny';
	$queryDenied = formPost(
		$base . '/i/?c=ClientAuth&a=authorize',
		$queryDenyFields,
		[],
		$fixture['cookieFile'],
	);
	$queryDeniedLocation = checkRedirectResponse($queryDenied, 'approval denial with redirect query');
	check(
		str_starts_with($queryDeniedLocation, TEST_QUERY_REDIRECT_URI . '&'),
		'approval appends error parameters to redirect query',
	);
	$queryDeniedParams = queryParams($queryDeniedLocation);
	check(($queryDeniedParams['existing'] ?? null) === '1', 'approval preserves existing redirect query');
	check(($queryDeniedParams['error'] ?? null) === 'access_denied', 'approval query denial error');
	check(($queryDeniedParams['state'] ?? null) === $state, 'approval query denial keeps state');
});

echo "ClientAuth authorize protocol integration passed.\n";
