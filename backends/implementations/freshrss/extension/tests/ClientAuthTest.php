<?php
declare(strict_types=1);

use Firebase\JWT\JWT;
use FreshRssClientAuth\ApiError;
use FreshRssClientAuth\Config;
use FreshRssClientAuth\Oidc;
use FreshRssClientAuth\Store;

final class FreshRSS_Context {
	public static string $authType = 'http_auth';

	public static function systemConf(): object {
		return (object) ['auth_type' => self::$authType];
	}
}

function check(bool $condition, string $message): void {
	if (!$condition) {
		fwrite(STDERR, "Failed: {$message}\n");
		exit(1);
	}
}

function base64UrlEncode(string $bytes): string {
	return rtrim(strtr(base64_encode($bytes), '+/', '-_'), '=');
}

function queryParams(string $url): array {
	$position = strpos($url, '?');
	if ($position === false) {
		return [];
	}
	parse_str(substr($url, $position + 1), $params);
	return $params;
}

function startPhpServer(string $router, array $environment): array {
	$socket = stream_socket_server('tcp://127.0.0.1:0', $errorCode, $errorMessage);
	if ($socket === false) {
		fwrite(STDERR, "Could not reserve port: {$errorMessage}\n");
		exit(1);
	}
	$address = (string) stream_socket_get_name($socket, false);
	fclose($socket);
	$port = (int) substr($address, strrpos($address, ':') + 1);
	$log = sys_get_temp_dir() . '/otium-php-server-' . bin2hex(random_bytes(6)) . '.log';
	$process = proc_open(
		[PHP_BINARY, '-S', '127.0.0.1:' . $port, $router],
		[
			0 => ['pipe', 'r'],
			1 => ['file', $log, 'a'],
			2 => ['file', $log, 'a'],
		],
		$pipes,
		null,
		array_merge(getenv(), $environment),
	);
	if (!is_resource($process)) {
		fwrite(STDERR, "Could not start PHP server\n");
		exit(1);
	}
	fclose($pipes[0]);
	$deadline = microtime(true) + 5;
	$ready = false;
	while (microtime(true) < $deadline) {
		$connection = @fsockopen('127.0.0.1', $port, $errorCode, $errorMessage, 0.1);
		if (is_resource($connection)) {
			fclose($connection);
			$ready = true;
			break;
		}
		usleep(20_000);
	}
	if (!$ready) {
		proc_terminate($process);
		proc_close($process);
		$serverLog = is_file($log) ? (string) file_get_contents($log) : '';
		fwrite(STDERR, "PHP server did not start:\n{$serverLog}\n");
		exit(1);
	}
	return ['base' => 'http://127.0.0.1:' . $port, 'log' => $log, 'process' => $process];
}

function stopPhpServer(array $server): void {
	if (isset($server['process']) && is_resource($server['process'])) {
		proc_terminate($server['process']);
		proc_close($server['process']);
	}
	if (isset($server['log']) && is_string($server['log']) && is_file($server['log'])) {
		@unlink($server['log']);
	}
}

function httpRequest(string $method, string $url, ?string $body = null, array $headers = []): array {
	$curl = curl_init($url);
	if ($curl === false) {
		fwrite(STDERR, "Could not initialize curl\n");
		exit(1);
	}
	$options = [
		CURLOPT_RETURNTRANSFER => true,
		CURLOPT_HEADER => true,
		CURLOPT_CUSTOMREQUEST => $method,
		CURLOPT_HTTPHEADER => $headers,
		CURLOPT_FOLLOWLOCATION => false,
		CURLOPT_TIMEOUT => 5,
	];
	if ($body !== null) {
		$options[CURLOPT_POSTFIELDS] = $body;
	}
	curl_setopt_array($curl, $options);
	$raw = curl_exec($curl);
	if (!is_string($raw)) {
		$error = curl_error($curl);
		curl_close($curl);
		fwrite(STDERR, "HTTP request failed: {$error}\n");
		exit(1);
	}
	$status = (int) curl_getinfo($curl, CURLINFO_RESPONSE_CODE);
	$headerSize = (int) curl_getinfo($curl, CURLINFO_HEADER_SIZE);
	curl_close($curl);
	$responseHeaders = [];
	$headerText = substr($raw, 0, $headerSize);
	$lines = preg_split('/\r\n/', trim($headerText));
	foreach (is_array($lines) ? $lines : [] as $line) {
		if (!str_contains($line, ':')) {
			continue;
		}
		[$name, $value] = explode(':', $line, 2);
		$responseHeaders[strtolower(trim($name))] = trim($value);
	}
	return [
		'status' => $status,
		'headers' => $responseHeaders,
		'body' => substr($raw, $headerSize),
	];
}

function removeDirectory(string $directory): void {
	if (!is_dir($directory)) {
		return;
	}
	$iterator = new RecursiveIteratorIterator(
		new RecursiveDirectoryIterator($directory, FilesystemIterator::SKIP_DOTS),
		RecursiveIteratorIterator::CHILD_FIRST,
	);
	foreach ($iterator as $item) {
		if ($item->isDir()) {
			rmdir($item->getPathname());
		} else {
			unlink($item->getPathname());
		}
	}
	rmdir($directory);
}

$extensionRoot = dirname(__DIR__);
$dataPath = sys_get_temp_dir() . '/otium-client-auth-' . bin2hex(random_bytes(8));
if (!mkdir($dataPath, 0700, true)) {
	fwrite(STDERR, "Could not create temp data directory\n");
	exit(1);
}
define('DATA_PATH', $dataPath);
$validClients = json_encode([
	'otium' => [
		'name' => 'Otium',
		'redirectUris' => ['dev.otium.reader://auth/callback'],
	],
], JSON_THROW_ON_ERROR);
putenv('CLIENT_AUTH_CLIENTS=' . $validClients);
require $extensionRoot . '/xExtension-ClientAuth/autoload.php';

$clients = Config::clients();
check(isset($clients['otium']) && $clients['otium']['name'] === 'Otium', 'client name');
check(Config::redirectAllowed('otium', 'dev.otium.reader://auth/callback'), 'allowed redirect');
check(!Config::redirectAllowed('otium', 'otium://auth/callback'), 'rejected old redirect');
check(Config::validRedirectUri('https://example.test/callback'), 'valid https redirect');
check(!Config::validRedirectUri('https://example.test/callback#fragment'), 'fragment rejected');
check(Config::validHttpUrl('https://idp.example/metadata'), 'valid https OIDC URL');
check(Config::validHttpUrl('http://127.0.0.1:8080/metadata'), 'loopback IPv4 HTTP OIDC URL');
check(Config::validHttpUrl('http://localhost:8080/metadata'), 'localhost HTTP OIDC URL');
check(Config::validHttpUrl('http://[::1]:8080/metadata'), 'loopback IPv6 HTTP OIDC URL');
check(!Config::validHttpUrl('http://idp.example/metadata'), 'non-loopback HTTP OIDC URL rejected');
check(!Config::validHttpUrl('http://192.168.1.10/metadata'), 'LAN HTTP OIDC URL rejected');

$issued = Store::issueToken('alice', 'otium');
check($issued['token'] !== '' && $issued['refreshToken'] !== '', 'issued token pair');
check((Store::findToken($issued['token'])['username'] ?? null) === 'alice', 'access token lookup');

$rotated = Store::rotateRefresh($issued['refreshToken'], 'otium');
check(is_array($rotated), 'refresh rotation');
check(Store::findToken($issued['token']) === null, 'old access revoked on rotation');
check(Store::rotateRefresh($issued['refreshToken'], 'otium') === null, 'old refresh single-use');
check((Store::findToken($rotated['token'])['username'] ?? null) === 'alice', 'rotated access valid');

Store::deleteToken($rotated['token']);
check(Store::findToken($rotated['token']) === null, 'revoked access invalid');
check(Store::rotateRefresh($rotated['refreshToken'], 'otium') === null, 'revoked refresh invalid');

$verifier = str_repeat('a', 43);
$code = Store::createCode('alice', 'otium', Store::challenge($verifier), 'dev.otium.reader://auth/callback');
check(Store::consumeCode($code, $verifier, 'otium', 'dev.otium.reader://auth/callback') !== null, 'code exchange');
check(Store::consumeCode($code, $verifier, 'otium', 'dev.otium.reader://auth/callback') === null, 'code single-use');

$approvalServer = startPhpServer(
	__DIR__ . '/approval-router.php',
	[
		'CLIENT_AUTH_CLIENTS' => $validClients,
		'OTIUM_TEST_DATA_PATH' => $dataPath,
	],
);
try {
	$approvalVerifier = str_repeat('b', 43);
	$approvalState = str_repeat('s', 16);
	$redirectUri = 'dev.otium.reader://auth/callback';
	$authorizeParams = [
		'c' => 'ClientAuth',
		'a' => 'authorize',
		'response_type' => 'code',
		'client_id' => 'otium',
		'redirect_uri' => $redirectUri,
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
			&& ($original['params']['client_id'] ?? '') === 'otium',
		'authorize login preserves original request',
	);

	$approval = httpRequest('GET', $authorizeUrl, null, ['Cookie: otium_test_auth=1']);
	check($approval['status'] === 200, 'authorize page renders');
	check(str_contains($approval['body'], 'Authorize Otium'), 'approval names client');
	check(str_contains($approval['body'], 'action="./?c=ClientAuth&amp;a=authorize"'), 'approval form action escaped once');
	check(!str_contains($approval['body'], '&amp;amp;'), 'approval form action not double escaped');
	check(str_contains($approval['body'], 'value="test-csrf-token"'), 'approval carries CSRF token');

	$postFields = $authorizeParams;
	unset($postFields['c'], $postFields['a']);
	$postUrl = $approvalServer['base'] . '/?c=ClientAuth&a=authorize';
	$postHeaders = [
		'Content-Type: application/x-www-form-urlencoded',
		'Cookie: otium_test_auth=1',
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
	check(str_starts_with($deniedLocation, $redirectUri . '?'), 'approval denial returns to client');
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
	check(str_starts_with($approvedLocation, $redirectUri . '?'), 'approval returns to client');
	$approvedParams = queryParams($approvedLocation);
	check(($approvedParams['state'] ?? '') === $approvalState, 'approval keeps state');
	$approvedCode = (string) ($approvedParams['code'] ?? '');
	check($approvedCode !== '', 'approval issues code');
	$approvedRecord = Store::consumeCode($approvedCode, $approvalVerifier, 'otium', $redirectUri);
	check(is_array($approvedRecord) && ($approvedRecord['username'] ?? '') === 'alice', 'approval code exchanges');

	$badRedirectFields = $postFields;
	$badRedirectFields['redirect_uri'] = 'otium://auth/callback';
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
}

$oidcDirectory = sys_get_temp_dir() . '/otium-oidc-' . bin2hex(random_bytes(8));
if (!mkdir($oidcDirectory, 0700, true)) {
	fwrite(STDERR, "Could not create temp OIDC directory\n");
	exit(1);
}
$key = openssl_pkey_new(['private_key_bits' => 2048, 'private_key_type' => OPENSSL_KEYTYPE_RSA]);
check($key !== false, 'generated OIDC key');
$privatePem = '';
check(openssl_pkey_export($key, $privatePem), 'exported OIDC key');
$keyDetails = openssl_pkey_get_details($key);
check(
	is_array($keyDetails) && isset($keyDetails['rsa']['n'], $keyDetails['rsa']['e']),
	'OIDC key details',
);
file_put_contents($oidcDirectory . '/jwks.json', json_encode([
	'keys' => [[
		'kty' => 'RSA',
		'use' => 'sig',
		'alg' => 'RS256',
		'kid' => 'test-key',
		'n' => base64UrlEncode($keyDetails['rsa']['n']),
		'e' => base64UrlEncode($keyDetails['rsa']['e']),
	]],
], JSON_THROW_ON_ERROR));
file_put_contents($oidcDirectory . '/methods.json', json_encode(['client_secret_basic'], JSON_THROW_ON_ERROR));

$oidcServer = startPhpServer(__DIR__ . '/oidc-router.php', ['OTIUM_TEST_DIR' => $oidcDirectory]);
$oidcClientId = 'client:id+with/% space';
$oidcClientSecret = 'secret:with+slash/% space';
$oidcRedirectUri = 'dev.otium.reader://auth/callback';
$oidcVerifier = str_repeat('c', 43);
$oidcIssuer = $oidcServer['base'];
$writeIdToken = static function (string $nonce) use (
	$oidcDirectory,
	$oidcIssuer,
	$oidcClientId,
	$privatePem,
): void {
	$now = time();
	$token = JWT::encode([
		'iss' => $oidcIssuer,
		'sub' => 'user-1',
		'aud' => $oidcClientId,
		'nonce' => $nonce,
		'preferred_username' => 'alice',
		'email' => 'alice@example.com',
		'iat' => $now,
		'exp' => $now + 300,
	], $privatePem, 'RS256', 'test-key');
	file_put_contents($oidcDirectory . '/id_token.txt', $token);
};
try {
	putenv('OIDC_ENABLED=true');
	putenv('OIDC_PROVIDER_METADATA_URL=' . $oidcServer['base'] . '/metadata');
	putenv('OIDC_CLIENT_ID=' . $oidcClientId);
	putenv('OIDC_CLIENT_SECRET=' . $oidcClientSecret);
	putenv('OIDC_REMOTE_USER_CLAIM=preferred_username');

	$writeIdToken('nonce-basic');
	$identity = Oidc::exchange('auth-code-1', $oidcVerifier, 'nonce-basic', $oidcRedirectUri);
	check(($identity['username'] ?? '') === 'alice', 'OIDC exchange username');
	check(($identity['email'] ?? '') === 'alice@example.com', 'OIDC exchange email');
	$basicRequest = json_decode(
		(string) file_get_contents($oidcDirectory . '/token-request.json'),
		true,
		16,
		JSON_THROW_ON_ERROR,
	);
	$expectedAuthorization = 'Basic ' . base64_encode(urlencode($oidcClientId) . ':' . urlencode($oidcClientSecret));
	check(
		($basicRequest['authorization'] ?? null) === $expectedAuthorization,
		'OIDC Basic credentials form-urlencoded',
	);
	$basicBody = [];
	parse_str((string) ($basicRequest['body'] ?? ''), $basicBody);
	check(($basicBody['grant_type'] ?? '') === 'authorization_code', 'OIDC token grant type');
	check(($basicBody['code'] ?? '') === 'auth-code-1', 'OIDC token code');
	check(($basicBody['redirect_uri'] ?? '') === $oidcRedirectUri, 'OIDC token redirect URI');
	check(($basicBody['code_verifier'] ?? '') === $oidcVerifier, 'OIDC token verifier');
	check(!isset($basicBody['client_secret']), 'OIDC Basic auth keeps secret out of body');

	file_put_contents($oidcDirectory . '/methods.json', json_encode(['client_secret_post'], JSON_THROW_ON_ERROR));
	$writeIdToken('nonce-post');
	$postIdentity = Oidc::exchange('auth-code-2', $oidcVerifier, 'nonce-post', $oidcRedirectUri);
	check(($postIdentity['username'] ?? '') === 'alice', 'OIDC post exchange username');
	$postRequest = json_decode(
		(string) file_get_contents($oidcDirectory . '/token-request.json'),
		true,
		16,
		JSON_THROW_ON_ERROR,
	);
	check(
		($postRequest['authorization'] ?? null) === null || ($postRequest['authorization'] ?? '') === '',
		'OIDC post auth omits Basic header',
	);
	$postBody = [];
	parse_str((string) ($postRequest['body'] ?? ''), $postBody);
	check(($postBody['client_id'] ?? '') === $oidcClientId, 'OIDC post client ID');
	check(($postBody['client_secret'] ?? '') === $oidcClientSecret, 'OIDC post client secret');
	check(($postBody['code'] ?? '') === 'auth-code-2', 'OIDC post code');

	file_put_contents($oidcDirectory . '/methods.json', json_encode(['client_secret_basic'], JSON_THROW_ON_ERROR));
	$writeIdToken('wrong-nonce');
	try {
		Oidc::exchange('auth-code-3', $oidcVerifier, 'expected-nonce', $oidcRedirectUri);
		check(false, 'OIDC token with wrong nonce rejected');
	} catch (ApiError $error) {
		check($error->status === 401 && $error->errorCode === 'invalid_grant', 'OIDC nonce error');
	}

	$tokenErrorFile = $oidcDirectory . '/token-error.json';
	file_put_contents($tokenErrorFile, json_encode([
		'status' => 503,
		'body' => '{"error":"temporarily_unavailable"}',
	], JSON_THROW_ON_ERROR));
	try {
		Oidc::exchange('auth-code-4', $oidcVerifier, 'nonce-basic', $oidcRedirectUri);
		check(false, 'OIDC provider outage rejected');
	} catch (ApiError $error) {
		check(
			$error->status === 502 && $error->errorCode === 'network_failure',
			'OIDC provider outage maps to network failure',
		);
	}

	file_put_contents($tokenErrorFile, json_encode([
		'status' => 401,
		'body' => '{"error":"invalid_client"}',
	], JSON_THROW_ON_ERROR));
	try {
		Oidc::exchange('auth-code-5', $oidcVerifier, 'nonce-basic', $oidcRedirectUri);
		check(false, 'OIDC provider misconfiguration rejected');
	} catch (ApiError $error) {
		check(
			$error->status === 400 && $error->errorCode === 'unsupported',
			'OIDC provider misconfiguration maps to unsupported',
		);
	}

	file_put_contents($tokenErrorFile, json_encode([
		'status' => 400,
		'body' => '{"error":"invalid_grant"}',
	], JSON_THROW_ON_ERROR));
	try {
		Oidc::exchange('auth-code-6', $oidcVerifier, 'nonce-basic', $oidcRedirectUri);
		check(false, 'OIDC invalid grant rejected');
	} catch (ApiError $error) {
		check(
			$error->status === 401 && $error->errorCode === 'invalid_grant',
			'OIDC invalid grant stays denied',
		);
	}

	file_put_contents($tokenErrorFile, json_encode([
		'status' => 200,
		'body' => '{"token_type":"Bearer"}',
	], JSON_THROW_ON_ERROR));
	try {
		Oidc::exchange('auth-code-7', $oidcVerifier, 'nonce-basic', $oidcRedirectUri);
		check(false, 'OIDC response missing id_token rejected');
	} catch (ApiError $error) {
		check(
			$error->status === 502 && $error->errorCode === 'network_failure',
			'OIDC response missing id_token maps to network failure',
		);
	}
	@unlink($tokenErrorFile);
} finally {
	@unlink($oidcDirectory . '/token-error.json');
	stopPhpServer($oidcServer);
	foreach ([
		'OIDC_ENABLED',
		'OIDC_PROVIDER_METADATA_URL',
		'OIDC_CLIENT_ID',
		'OIDC_CLIENT_SECRET',
		'OIDC_REMOTE_USER_CLAIM',
	] as $name) {
		putenv($name);
	}
	removeDirectory($oidcDirectory);
}

putenv('CLIENT_AUTH_CLIENTS={bad');
try {
	Config::clients();
	check(false, 'invalid clients config should fail');
} catch (ApiError $error) {
	check($error->status === 500, 'invalid clients config status');
}
putenv('CLIENT_AUTH_CLIENTS');
removeDirectory($dataPath);
