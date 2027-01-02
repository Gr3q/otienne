<?php
declare(strict_types=1);

const FRESHRSS_IMAGE = 'freshrss/freshrss@sha256:31b0acfcb8e11600aa6ce697ff8d9d7ea620c85d766e5e764f487b433d20d066';
const FRESHRSS_USERNAME = 'admin';
const FRESHRSS_PASSWORD = 'adminpass';
const FRESHRSS_API_PASSWORD = 'apipass';

function freshRSSRunCommand(array $command): array {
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

function waitForFreshRSSHttp(string $url, int $timeoutSeconds = 60): void {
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

function removeFreshRSSFixtureDirectory(string $tempRoot): void {
	if (!is_dir($tempRoot)) {
		return;
	}
	freshRSSRunCommand([
		'docker', 'run', '--rm', '--entrypoint', 'sh',
		'-v', $tempRoot . ':/target',
		FRESHRSS_IMAGE,
		'-c', 'find /target -mindepth 1 -maxdepth 1 -exec rm -rf {} +',
	]);
	removeDirectory($tempRoot);
}

function startFreshRSSFixture(array $options = []): array {
	$docker = freshRSSRunCommand(['docker', 'version', '--format', '{{.Server.Version}}']);
	if ($docker['code'] !== 0) {
		throw new RuntimeException(
			"Docker is required for FreshRSS extension integration tests.\n{$docker['stderr']}",
		);
	}

	$apiEnabled = $options['apiEnabled'] ?? true;
	$authType = $options['authType'] ?? 'form';
	$extensionsEnabled = $options['extensionsEnabled'] ?? ['ClientAuth' => true, 'CalmColumn' => true];
	$copyExtensions = $options['copyExtensions'] ?? ['ClientAuth', 'CalmColumn'];
	$clients = $options['clients'] ?? TEST_CLIENT_AUTH_CLIENTS;

	$token = bin2hex(random_bytes(8));
	$container = 'calmcolumn-freshrss-it-' . $token;
	$port = freePort();
	$base = 'http://127.0.0.1:' . $port;
	$tempRoot = sys_get_temp_dir() . '/calmcolumn-freshrss-it-' . $token;
	$dataDirectory = $tempRoot . '/data';
	$extensionsDirectory = $tempRoot . '/extensions';
	$cookieFile = $tempRoot . '/cookies.txt';
	$containerCreated = false;

	try {
		if (!mkdir($dataDirectory . '/config', 0700, true)) {
			throw new RuntimeException('Could not create FreshRSS integration data directory');
		}
		if (!mkdir($extensionsDirectory, 0700, true)) {
			throw new RuntimeException('Could not create FreshRSS integration extensions directory');
		}

		$enabled = [];
		foreach ($extensionsEnabled as $name => $isEnabled) {
			if (!is_string($name) || !is_bool($isEnabled)) {
				throw new RuntimeException('Invalid extensionsEnabled fixture option');
			}
			if ($isEnabled) {
				$enabled[$name] = true;
			}
		}
		file_put_contents(
			$dataDirectory . '/config.custom.php',
			"<?php\nreturn ['extensions_enabled' => " . var_export($enabled, true) . "];\n",
		);
		foreach ($copyExtensions as $extensionDirectory) {
			if (!is_string($extensionDirectory) || $extensionDirectory === '') {
				throw new RuntimeException('Invalid copyExtensions fixture option');
			}
			copyDirectory(
				dirname(__DIR__, 2) . '/xExtension-' . $extensionDirectory,
				$extensionsDirectory . '/xExtension-' . $extensionDirectory,
			);
		}

		$installArgs = $apiEnabled ? ['--api-enabled'] : [];
		$installArgs = array_merge($installArgs, [
			'--auth-type', $authType,
			'--base-url', $base,
			'--default-user', FRESHRSS_USERNAME,
			'--language', 'en',
		]);
		$userArgs = [
			'--user', FRESHRSS_USERNAME,
			'--password', FRESHRSS_PASSWORD,
			'--email', 'admin@example.test',
			'--api-password', FRESHRSS_API_PASSWORD,
			'--language', 'en',
		];
		$dockerRun = freshRSSRunCommand([
			'docker', 'run', '-d',
			'--name', $container,
			'-p', "127.0.0.1:{$port}:80",
			'-e', 'CLIENT_AUTH_CLIENTS=' . $clients,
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
		waitForFreshRSSHttp($base . '/i/');

		return [
			'base' => $base,
			'port' => $port,
			'container' => $container,
			'tempRoot' => $tempRoot,
			'cookieFile' => $cookieFile,
		];
	} catch (Throwable $error) {
		if ($containerCreated) {
			freshRSSRunCommand(['docker', 'rm', '-f', $container]);
		}
		if (is_dir($tempRoot)) {
			removeFreshRSSFixtureDirectory($tempRoot);
		}
		throw $error;
	}
}

function freshRSSLogs(array $fixture): string {
	$logs = freshRSSRunCommand(['docker', 'logs', $fixture['container']]);
	return $logs['stdout'] . $logs['stderr'];
}

function stopFreshRSSFixture(array $fixture): void {
	if (($fixture['container'] ?? '') !== '') {
		freshRSSRunCommand(['docker', 'rm', '-f', $fixture['container']]);
	}
	if (is_string($fixture['tempRoot'] ?? null)) {
		removeFreshRSSFixtureDirectory($fixture['tempRoot']);
	}
}

function assertFreshRSSLogsClean(array $fixture): void {
	$combinedLogs = freshRSSLogs($fixture);
	check(
		preg_match('/PHP (Warning|Notice|Deprecated|Fatal error)|Undefined property/i', $combinedLogs) !== 1,
		"FreshRSS logged PHP warnings or errors:\n" . substr($combinedLogs, 0, 4000),
	);
}

function withFreshRSSFixture(array $options, callable $test): void {
	$fixture = startFreshRSSFixture($options);
	try {
		$test($fixture);
		assertFreshRSSLogsClean($fixture);
	} catch (Throwable $error) {
		$logs = freshRSSLogs($fixture);
		if ($logs !== '') {
			fwrite(STDERR, "FreshRSS container logs:\n" . substr($logs, 0, 4000) . "\n");
		}
		throw $error;
	} finally {
		stopFreshRSSFixture($fixture);
	}
}

function freshPkcePair(): array {
	$verifier = base64UrlEncode(random_bytes(32));
	return [
		'verifier' => $verifier,
		'challenge' => base64UrlEncode(hash('sha256', $verifier, true)),
	];
}

function freshState(): string {
	return base64UrlEncode(random_bytes(16));
}

function freshAuthorizationParams(string $state, string $challenge, array $overrides = []): array {
	$params = [
		'c' => 'ClientAuth',
		'a' => 'authorize',
		'response_type' => 'code',
		'client_id' => TEST_CLIENT_ID,
		'redirect_uri' => TEST_REDIRECT_URI,
		'state' => $state,
		'code_challenge' => $challenge,
		'code_challenge_method' => 'S256',
	];
	foreach ($overrides as $key => $value) {
		if ($value === null) {
			unset($params[$key]);
		} else {
			$params[$key] = $value;
		}
	}
	return $params;
}

function freshAuthorizationUrl(string $base, array $params): string {
	return $base . '/i/?' . http_build_query($params, '', '&', PHP_QUERY_RFC3986);
}

function loginFreshRSS(array $fixture): void {
	$pkce = freshPkcePair();
	$state = freshState();
	$authorizeUrl = freshAuthorizationUrl(
		$fixture['base'],
		freshAuthorizationParams($state, $pkce['challenge']),
	);
	$loginPage = httpRequest('GET', $authorizeUrl, null, [], $fixture['cookieFile']);
	check($loginPage['status'] === 200, 'FreshRSS login page status');
	check(str_contains($loginPage['body'], 'passwordPlain'), 'FreshRSS login form is rendered');
	$loginFields = parseFormHiddenInputs($loginPage['body'], 'passwordPlain');
	check(isset($loginFields['original_request']), 'FreshRSS login preserves original request');
	$loginFields['username'] = FRESHRSS_USERNAME;
	$loginFields['passwordPlain'] = FRESHRSS_PASSWORD;
	$login = formPost($fixture['base'] . '/i/?c=auth&a=login', $loginFields, [], $fixture['cookieFile']);
	check($login['status'] === 302, 'FreshRSS login redirects');
	$loginLocation = $login['headers']['location'] ?? '';
	check(
		str_contains($loginLocation, 'c=ClientAuth') && str_contains($loginLocation, 'a=authorize'),
		'FreshRSS login returns to ClientAuth authorize',
	);
}

function freshApprovalFields(array $fixture, array $params): array {
	$approval = httpRequest(
		'GET',
		freshAuthorizationUrl($fixture['base'], $params),
		null,
		[],
		$fixture['cookieFile'],
	);
	check($approval['status'] === 200, 'approval page status');
	check(
		($approval['headers']['content-type'] ?? '') === 'text/html; charset=UTF-8',
		'approval page content type',
	);
	$fields = parseFormHiddenInputs($approval['body'], 'client_id');
	check(isset($fields['_csrf']) && $fields['_csrf'] !== '', 'approval page has FreshRSS CSRF token');
	return ['response' => $approval, 'fields' => $fields];
}

function issueFreshAuthorizationCode(
	array $fixture,
	string $verifier,
	string $challenge,
	string $state,
	string $redirectUri = TEST_REDIRECT_URI,
	string $clientId = TEST_CLIENT_ID,
): array {
	$params = freshAuthorizationParams($state, $challenge, [
		'client_id' => $clientId,
		'redirect_uri' => $redirectUri,
	]);
	$approval = freshApprovalFields($fixture, $params);
	$fields = $approval['fields'];
	$fields['decision'] = 'approve';
	$response = formPost(
		$fixture['base'] . '/i/?c=ClientAuth&a=authorize',
		$fields,
		[],
		$fixture['cookieFile'],
	);
	$location = checkRedirectResponse($response, 'authorization approve');
	$query = queryParams($location);
	check(($query['state'] ?? null) === $state, 'authorization approve keeps state');
	$code = $query['code'] ?? null;
	check(is_string($code) && $code !== '', 'authorization approve issues code');
	return [
		'code' => $code,
		'location' => $location,
		'query' => $query,
		'response' => $response,
	];
}

function freshTokenRequest(array $fixture, array $fields): array {
	return formPost($fixture['base'] . '/api/misc.php?ext=ClientAuth&action=token', $fields);
}

function freshUserinfoRequest(array $fixture, ?string $token): array {
	$headers = $token === null ? [] : ['Authorization: Bearer ' . $token];
	return httpRequest('GET', $fixture['base'] . '/api/misc.php?ext=ClientAuth&action=userinfo', null, $headers);
}

function freshRevokeBearer(array $fixture, string $token): array {
	return httpRequest(
		'POST',
		$fixture['base'] . '/api/misc.php?ext=ClientAuth&action=revoke',
		'',
		['Authorization: Bearer ' . $token],
	);
}

function freshRevokeFormToken(array $fixture, string $token): array {
	return formPost($fixture['base'] . '/api/misc.php?ext=ClientAuth&action=revoke', ['token' => $token]);
}
