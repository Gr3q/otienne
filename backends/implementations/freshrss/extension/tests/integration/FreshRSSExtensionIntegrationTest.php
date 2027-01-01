<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';

const FRESHRSS_IMAGE = 'freshrss/freshrss@sha256:31b0acfcb8e11600aa6ce697ff8d9d7ea620c85d766e5e764f487b433d20d066';
const FRESHRSS_USERNAME = 'admin';
const FRESHRSS_PASSWORD = 'adminpass';
const FRESHRSS_API_PASSWORD = 'apipass';
const CLIENT_ID = TEST_CLIENT_ID;
const REDIRECT_URI = TEST_REDIRECT_URI;
const CLIENT_ID_VALUE = TEST_CLIENT_AUTH_CLIENTS;

function runCommand(array $command): array {
	$process = proc_open($command, [
		0 => ['pipe', 'r'],
		1 => ['pipe', 'w'],
		2 => ['pipe', 'w'],
	], $pipes);
	if (!is_resource($process)) {
		throw new RuntimeException('Could not start ' . $command[0]);
	}
	fclose($pipes[0]);
	$stdout = (string) stream_get_contents($pipes[1]);
	fclose($pipes[1]);
	$stderr = (string) stream_get_contents($pipes[2]);
	fclose($pipes[2]);
	$code = proc_close($process);
	return ['code' => $code, 'stdout' => $stdout, 'stderr' => $stderr];
}

function waitForHttp(string $url, int $timeoutSeconds = 60): void {
	$deadline = time() + $timeoutSeconds;
	while (time() < $deadline) {
		$curl = curl_init($url);
		if ($curl === false) {
			throw new RuntimeException('Could not initialize curl');
		}
		curl_setopt_array($curl, [
			CURLOPT_RETURNTRANSFER => true,
			CURLOPT_FOLLOWLOCATION => false,
			CURLOPT_CONNECTTIMEOUT => 1,
			CURLOPT_TIMEOUT => 2,
		]);
		curl_exec($curl);
		$status = (int) curl_getinfo($curl, CURLINFO_RESPONSE_CODE);
		curl_close($curl);
		if ($status >= 200 && $status < 500) {
			return;
		}
		usleep(250_000);
	}
	throw new RuntimeException("FreshRSS did not respond at {$url}");
}

$docker = runCommand(['docker', 'version', '--format', '{{.Server.Version}}']);
if ($docker['code'] !== 0) {
	fwrite(STDERR, "Docker is required for FreshRSS extension integration tests.\n{$docker['stderr']}");
	exit(1);
}

$token = bin2hex(random_bytes(8));
$container = 'otium-freshrss-it-' . $token;
$port = freePort();
$base = 'http://127.0.0.1:' . $port;
$tempRoot = sys_get_temp_dir() . '/otium-freshrss-it-' . $token;
$dataDirectory = $tempRoot . '/data';
$extensionsDirectory = $tempRoot . '/extensions';
$cookieFile = $tempRoot . '/cookies.txt';
$containerCreated = false;
$logFailure = false;

try {
	if (!mkdir($dataDirectory . '/config', 0700, true)) {
		throw new RuntimeException('Could not create FreshRSS integration data directory');
	}
	if (!mkdir($extensionsDirectory, 0700, true)) {
		throw new RuntimeException('Could not create FreshRSS integration extensions directory');
	}
	file_put_contents(
		$dataDirectory . '/config.custom.php',
		"<?php\nreturn ['extensions_enabled' => ['ClientAuth' => true, 'Otium' => true]];\n",
	);
	copyDirectory(dirname(__DIR__, 2) . '/xExtension-ClientAuth', $extensionsDirectory . '/xExtension-ClientAuth');
	copyDirectory(dirname(__DIR__, 2) . '/xExtension-Otium', $extensionsDirectory . '/xExtension-Otium');

	$installArgs = [
		'--api-enabled',
		'--base-url', $base,
		'--default-user', FRESHRSS_USERNAME,
		'--language', 'en',
	];
	$userArgs = [
		'--user', FRESHRSS_USERNAME,
		'--password', FRESHRSS_PASSWORD,
		'--email', 'admin@example.test',
		'--api-password', FRESHRSS_API_PASSWORD,
		'--language', 'en',
	];
	$dockerRun = runCommand([
		'docker', 'run', '-d',
		'--name', $container,
		'-p', "127.0.0.1:{$port}:80",
		'-e', 'CLIENT_AUTH_CLIENTS=' . CLIENT_ID_VALUE,
		'-e', 'FRESHRSS_INSTALL=' . implode(' ', $installArgs),
		'-e', 'FRESHRSS_USER=' . implode(' ', $userArgs),
		'-v', $dataDirectory . ':/var/www/FreshRSS/data',
		'-v', $extensionsDirectory . ':/var/www/FreshRSS/extensions',
		FRESHRSS_IMAGE,
	]);
	if ($dockerRun['code'] !== 0) {
		throw new RuntimeException("Could not start FreshRSS container:\n{$dockerRun['stderr']}");
	}
	$containerCreated = true;
	waitForHttp($base . '/i/');

	try {
		$metadata = httpRequest('GET', $base . '/api/misc.php?ext=ClientAuth&action=metadata');
		check($metadata['status'] === 200, 'ClientAuth metadata status');
		$clientMetadata = jsonBody($metadata);
		check(($clientMetadata['protocol'] ?? null) === 2, 'ClientAuth metadata protocol');
		check(($clientMetadata['auth_type'] ?? null) === 'form', 'ClientAuth metadata auth type');
		check(array_key_exists('oidc', $clientMetadata) && $clientMetadata['oidc'] === null, 'ClientAuth metadata OIDC absent');

		$otiumMetadata = httpRequest('GET', $base . '/api/misc.php?ext=Otium&action=metadata');
		check($otiumMetadata['status'] === 200, 'Otium metadata status');
		$otium = jsonBody($otiumMetadata);
		check(($otium['protocol'] ?? null) === 1 && ($otium['implemented'] ?? true) === false, 'Otium metadata stub');

		$unauthenticatedUserinfo = httpRequest('GET', $base . '/api/misc.php?ext=ClientAuth&action=userinfo');
		check($unauthenticatedUserinfo['status'] === 401, 'unauthenticated userinfo rejected');

		$verifier = base64UrlEncode(random_bytes(32));
		$challenge = base64UrlEncode(hash('sha256', $verifier, true));
		$state = base64UrlEncode(random_bytes(16));
		$authorizeParams = [
			'c' => 'ClientAuth',
			'a' => 'authorize',
			'response_type' => 'code',
			'client_id' => CLIENT_ID,
			'redirect_uri' => REDIRECT_URI,
			'state' => $state,
			'code_challenge' => $challenge,
			'code_challenge_method' => 'S256',
		];
		$authorizeUrl = $base . '/i/?' . http_build_query($authorizeParams, '', '&', PHP_QUERY_RFC3986);

		$loginPage = httpRequest('GET', $authorizeUrl, null, [], $cookieFile);
		check($loginPage['status'] === 200, 'unauthenticated authorize returns FreshRSS login page');
		check(str_contains($loginPage['body'], 'passwordPlain'), 'FreshRSS login form is rendered');
		$loginFields = parseFormHiddenInputs($loginPage['body'], 'passwordPlain');
		check(isset($loginFields['original_request']), 'FreshRSS login preserves original request');
		$loginFields['username'] = FRESHRSS_USERNAME;
		$loginFields['passwordPlain'] = FRESHRSS_PASSWORD;
		$login = formPost($base . '/i/?c=auth&a=login', $loginFields, [], $cookieFile);
		check($login['status'] === 302, 'FreshRSS login redirects');
		$loginLocation = $login['headers']['location'] ?? '';
		check(str_contains($loginLocation, 'c=ClientAuth') && str_contains($loginLocation, 'a=authorize'), 'login returns to ClientAuth authorize');

		$approval = httpRequest('GET', absoluteUrl($base, $loginLocation), null, [], $cookieFile);
		check($approval['status'] === 200, 'approval page status');
		check(str_contains($approval['body'], 'Authorize Otium'), 'approval page names client');
		check(str_contains($approval['body'], FRESHRSS_USERNAME), 'approval page names FreshRSS user');
		$approvalFields = parseFormHiddenInputs($approval['body'], 'client_id');
		check(isset($approvalFields['_csrf']), 'approval page has FreshRSS CSRF token');

		$denyFields = $approvalFields;
		$denyFields['decision'] = 'deny';
		$denied = formPost($base . '/i/?c=ClientAuth&a=authorize', $denyFields, [], $cookieFile);
		check($denied['status'] === 302, 'approval denial redirects');
		check($denied['body'] === '', 'approval denial has clean body');
		$deniedLocation = $denied['headers']['location'] ?? '';
		check(str_starts_with($deniedLocation, REDIRECT_URI . '?'), 'approval denial returns to redirect URI');
		parse_str((string) parse_url($deniedLocation, PHP_URL_QUERY), $deniedParams);
		check(($deniedParams['error'] ?? null) === 'access_denied', 'approval denial error code');
		check(($deniedParams['state'] ?? null) === $state, 'approval denial keeps state');

		$approval = httpRequest('GET', $authorizeUrl, null, [], $cookieFile);
		check($approval['status'] === 200, 'second approval page status');
		$approveFields = parseFormHiddenInputs($approval['body'], 'client_id');
		$approveFields['decision'] = 'approve';
		$approved = formPost($base . '/i/?c=ClientAuth&a=authorize', $approveFields, [], $cookieFile);
		check($approved['status'] === 302, 'approval redirects');
		check($approved['body'] === '', 'approval response has clean body');
		$approvedLocation = $approved['headers']['location'] ?? '';
		parse_str((string) parse_url($approvedLocation, PHP_URL_QUERY), $approvedParams);
		$code = $approvedParams['code'] ?? null;
		check(is_string($code) && $code !== '', 'approval issues authorization code');
		check(($approvedParams['state'] ?? null) === $state, 'approval keeps state');

		$badRedirectFields = $approveFields;
		$badRedirectFields['redirect_uri'] = 'otium://auth/callback';
		$badRedirect = formPost($base . '/i/?c=ClientAuth&a=authorize', $badRedirectFields, [], $cookieFile);
		check($badRedirect['status'] === 400, 'approval rejects unregistered redirect');
		check($badRedirect['body'] === 'Bad Request!', 'approval error has clean body');

		$tokenUrl = $base . '/api/misc.php?ext=ClientAuth&action=token';
		$tokenResponse = formPost($tokenUrl, [
			'grant_type' => 'authorization_code',
			'client_id' => CLIENT_ID,
			'code' => $code,
			'redirect_uri' => REDIRECT_URI,
			'code_verifier' => $verifier,
		]);
		check($tokenResponse['status'] === 200, 'authorization code exchange');
		$tokens = jsonBody($tokenResponse);
		$accessToken = $tokens['access_token'] ?? null;
		$refreshToken = $tokens['refresh_token'] ?? null;
		check(is_string($accessToken) && $accessToken !== '' && is_string($refreshToken) && $refreshToken !== '', 'token pair issued');
		check(($tokens['token_type'] ?? null) === 'Bearer' && ($tokens['expires_in'] ?? null) === 3600, 'token response shape');

		$replay = formPost($tokenUrl, [
			'grant_type' => 'authorization_code',
			'client_id' => CLIENT_ID,
			'code' => $code,
			'redirect_uri' => REDIRECT_URI,
			'code_verifier' => $verifier,
		]);
		check($replay['status'] === 401, 'authorization code is single-use');

		$userinfo = httpRequest('GET', $base . '/api/misc.php?ext=ClientAuth&action=userinfo', null, [
			'Authorization: Bearer ' . $accessToken,
		]);
		check($userinfo['status'] === 200, 'userinfo status');
		$identity = jsonBody($userinfo);
		check(($identity['sub'] ?? null) === FRESHRSS_USERNAME, 'userinfo subject');

		$refresh = formPost($tokenUrl, [
			'grant_type' => 'refresh_token',
			'client_id' => CLIENT_ID,
			'refresh_token' => $refreshToken,
		]);
		check($refresh['status'] === 200, 'refresh rotation status');
		$rotated = jsonBody($refresh);
		$newAccessToken = $rotated['access_token'] ?? null;
		$newRefreshToken = $rotated['refresh_token'] ?? null;
		check(is_string($newAccessToken) && $newAccessToken !== '' && $newAccessToken !== $accessToken, 'refresh rotates access token');
		check(is_string($newRefreshToken) && $newRefreshToken !== '' && $newRefreshToken !== $refreshToken, 'refresh rotates refresh token');

		$oldAccess = httpRequest('GET', $base . '/api/misc.php?ext=ClientAuth&action=userinfo', null, [
			'Authorization: Bearer ' . $accessToken,
		]);
		check($oldAccess['status'] === 401, 'old access token rejected after rotation');
		$oldRefresh = formPost($tokenUrl, [
			'grant_type' => 'refresh_token',
			'client_id' => CLIENT_ID,
			'refresh_token' => $refreshToken,
		]);
		check($oldRefresh['status'] === 401, 'old refresh token rejected after rotation');
		$newUserinfo = httpRequest('GET', $base . '/api/misc.php?ext=ClientAuth&action=userinfo', null, [
			'Authorization: Bearer ' . $newAccessToken,
		]);
		check($newUserinfo['status'] === 200, 'rotated access token valid');

		$revoke = httpRequest('POST', $base . '/api/misc.php?ext=ClientAuth&action=revoke', '', [
			'Authorization: Bearer ' . $newAccessToken,
		]);
		check($revoke['status'] === 204, 'revocation status');
		$revoked = httpRequest('GET', $base . '/api/misc.php?ext=ClientAuth&action=userinfo', null, [
			'Authorization: Bearer ' . $newAccessToken,
		]);
		check($revoked['status'] === 401, 'revoked access token rejected');
		$revokedRefresh = formPost($tokenUrl, [
			'grant_type' => 'refresh_token',
			'client_id' => CLIENT_ID,
			'refresh_token' => $newRefreshToken,
		]);
		check($revokedRefresh['status'] === 401, 'revoked refresh token rejected');
	} catch (Throwable $error) {
		$logFailure = true;
		throw $error;
	}

	$logs = runCommand(['docker', 'logs', $container]);
	$combinedLogs = $logs['stdout'] . $logs['stderr'];
	check(
		preg_match('/PHP (Warning|Notice|Deprecated|Fatal error)|Undefined property/i', $combinedLogs) !== 1,
		"FreshRSS logged PHP warnings or errors:\n" . substr($combinedLogs, 0, 4000),
	);
} catch (Throwable $error) {
	if ($containerCreated && !$logFailure) {
		$logs = runCommand(['docker', 'logs', $container]);
		$combinedLogs = $logs['stdout'] . $logs['stderr'];
		if ($combinedLogs !== '') {
			fwrite(STDERR, "FreshRSS container logs:\n" . substr($combinedLogs, 0, 4000) . "\n");
		}
	}
	fwrite(STDERR, 'FreshRSS extension integration failed: ' . $error->getMessage() . "\n");
	$exitCode = 1;
} finally {
	if ($containerCreated) {
		runCommand(['docker', 'rm', '-f', $container]);
		runCommand([
			'docker', 'run', '--rm', '--entrypoint', 'sh',
			'-v', $tempRoot . ':/target',
			FRESHRSS_IMAGE,
			'-c', 'find /target -mindepth 1 -maxdepth 1 -exec rm -rf {} +',
		]);
	}
	removeDirectory($tempRoot);
}

if (isset($exitCode)) {
	exit($exitCode);
}
echo "FreshRSS extension integration passed.\n";
