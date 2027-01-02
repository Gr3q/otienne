<?php
declare(strict_types=1);

const TEST_CLIENT_ID = 'calmcolumn';
const TEST_REDIRECT_URI = 'dev.calmcolumn.reader://auth/callback';
const TEST_ALT_REDIRECT_URI = 'https://calmcolumn.example/callback';
const TEST_SHARED_REDIRECT_URI = 'https://shared.example/callback';
const TEST_QUERY_REDIRECT_URI = 'https://calmcolumn.example/callback?existing=1';
const TEST_TRAILING_QUERY_REDIRECT_URI = 'https://calmcolumn.example/callback?';
const TEST_SECOND_CLIENT_ID = 'other';
const TEST_SECOND_REDIRECT_URI = 'https://other.example/callback';
const TEST_CLIENT_AUTH_CLIENTS = '{"calmcolumn":{"name":"CalmColumn","redirectUris":["dev.calmcolumn.reader://auth/callback","https://calmcolumn.example/callback","https://shared.example/callback","https://calmcolumn.example/callback?existing=1","https://calmcolumn.example/callback?"]},"other":{"name":"Other App","redirectUris":["https://other.example/callback","https://shared.example/callback"]}}';

set_exception_handler(static function (Throwable $error): void {
	fwrite(STDERR, 'Failed: ' . $error->getMessage() . "\n");
	exit(1);
});

function check(bool $condition, string $message): void {
	if (!$condition) {
		throw new RuntimeException($message);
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

function freePort(): int {
	$socket = stream_socket_server('tcp://127.0.0.1:0', $errorCode, $errorMessage);
	if ($socket === false) {
		throw new RuntimeException("Could not reserve port: {$errorMessage}");
	}
	$address = (string) stream_socket_get_name($socket, false);
	fclose($socket);
	return (int) substr($address, strrpos($address, ':') + 1);
}

function startPhpServer(string $router, array $environment): array {
	$port = freePort();
	$log = sys_get_temp_dir() . '/calmcolumn-php-server-' . bin2hex(random_bytes(6)) . '.log';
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
		throw new RuntimeException('Could not start PHP server');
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
		throw new RuntimeException("PHP server did not start:\n{$serverLog}");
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

function httpRequest(
	string $method,
	string $url,
	?string $body = null,
	array $headers = [],
	?string $cookieFile = null,
): array {
	$curl = curl_init($url);
	if ($curl === false) {
		throw new RuntimeException('Could not initialize curl');
	}
	$options = [
		CURLOPT_RETURNTRANSFER => true,
		CURLOPT_HEADER => true,
		CURLOPT_CUSTOMREQUEST => $method,
		CURLOPT_HTTPHEADER => $headers,
		CURLOPT_FOLLOWLOCATION => false,
		CURLOPT_TIMEOUT => 15,
	];
	if ($body !== null) {
		$options[CURLOPT_POSTFIELDS] = $body;
	}
	if ($cookieFile !== null) {
		$options[CURLOPT_COOKIEFILE] = $cookieFile;
		$options[CURLOPT_COOKIEJAR] = $cookieFile;
	}
	curl_setopt_array($curl, $options);
	$raw = curl_exec($curl);
	if (!is_string($raw)) {
		$error = curl_error($curl);
		curl_close($curl);
		throw new RuntimeException("HTTP request failed: {$error}");
	}
	$status = (int) curl_getinfo($curl, CURLINFO_RESPONSE_CODE);
	$headerSize = (int) curl_getinfo($curl, CURLINFO_HEADER_SIZE);
	curl_close($curl);
	$responseHeaders = [];
	$lines = preg_split('/\r\n/', trim(substr($raw, 0, $headerSize)));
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

function formPost(string $url, array $fields, array $headers = [], ?string $cookieFile = null): array {
	$headers[] = 'Content-Type: application/x-www-form-urlencoded';
	return httpRequest('POST', $url, http_build_query($fields, '', '&', PHP_QUERY_RFC3986), $headers, $cookieFile);
}

function jsonBody(array $response): array {
	try {
		$decoded = json_decode($response['body'], true, 64, JSON_THROW_ON_ERROR);
	} catch (Throwable $error) {
		throw new RuntimeException('Expected JSON response, got: ' . substr($response['body'], 0, 200));
	}
	if (!is_array($decoded)) {
		throw new RuntimeException('Expected JSON object response');
	}
	return $decoded;
}

function responseSummary(array $response): string {
	$body = is_string($response['body'] ?? null) ? $response['body'] : '';
	return 'HTTP ' . (int) $response['status'] . ' body=' . substr($body, 0, 300);
}

function checkJsonResponse(array $response, int $status, string $label): array {
	check(
		$response['status'] === $status,
		"{$label}: expected HTTP {$status}, got " . responseSummary($response),
	);
	check(
		($response['headers']['content-type'] ?? '') === 'application/json; charset=UTF-8',
		"{$label}: expected JSON content type, got " . ($response['headers']['content-type'] ?? 'missing'),
	);
	check(
		($response['headers']['cache-control'] ?? '') === 'no-store',
		"{$label}: expected Cache-Control: no-store",
	);
	check(
		($response['headers']['x-content-type-options'] ?? '') === 'nosniff',
		"{$label}: expected X-Content-Type-Options: nosniff",
	);
	return jsonBody($response);
}

function checkJsonError(array $response, int $status, string $error, string $label): void {
	$body = checkJsonResponse($response, $status, $label);
	check(
		($response['headers']['pragma'] ?? '') === 'no-cache',
		"{$label}: expected Pragma: no-cache",
	);
	check($body === ['error' => $error], "{$label}: expected error {$error}, got " . $response['body']);
}

function checkHeader(array $response, string $name, string $expected, string $label): void {
	$value = $response['headers'][strtolower($name)] ?? null;
	check(
		$value === $expected,
		"{$label}: expected {$name}: {$expected}, got " . ($value ?? 'missing'),
	);
}

function checkPlainResponse(array $response, int $status, string $expectedBody, string $label): void {
	check(
		$response['status'] === $status,
		"{$label}: expected HTTP {$status}, got " . responseSummary($response),
	);
	check(
		($response['headers']['content-type'] ?? '') === 'text/plain; charset=UTF-8',
		"{$label}: expected text/plain content type, got " . ($response['headers']['content-type'] ?? 'missing'),
	);
	check($response['body'] === $expectedBody, "{$label}: expected body {$expectedBody}, got {$response['body']}");
}

function checkRedirectResponse(array $response, string $label, bool $expectNoStore = true): string {
	check(
		$response['status'] === 302,
		"{$label}: expected HTTP 302, got " . responseSummary($response),
	);
	check($response['body'] === '', "{$label}: expected empty redirect body");
	if ($expectNoStore) {
		check(
			($response['headers']['cache-control'] ?? '') === 'no-store',
			"{$label}: expected Cache-Control: no-store",
		);
	}
	$location = $response['headers']['location'] ?? '';
	check(is_string($location) && $location !== '', "{$label}: expected Location header");
	return $location;
}

function checkEmptySuccessResponse(array $response, string $label): void {
	check(
		$response['status'] === 200,
		"{$label}: expected HTTP 200, got " . responseSummary($response),
	);
	check($response['body'] === '', "{$label}: expected empty response body");
	check(
		!array_key_exists('content-type', $response['headers']),
		"{$label}: expected empty response without Content-Type, got " . ($response['headers']['content-type'] ?? 'missing'),
	);
	check(
		($response['headers']['cache-control'] ?? '') === 'no-store',
		"{$label}: expected Cache-Control: no-store",
	);
	check(
		($response['headers']['pragma'] ?? '') === 'no-cache',
		"{$label}: expected Pragma: no-cache",
	);
	check(
		($response['headers']['x-content-type-options'] ?? '') === 'nosniff',
		"{$label}: expected X-Content-Type-Options: nosniff",
	);
}

function checkTokenResponse(array $response, string $label): array {
	$body = checkJsonResponse($response, 200, $label);
	check(($response['headers']['pragma'] ?? '') === 'no-cache', "{$label}: expected Pragma: no-cache");
	$keys = array_keys($body);
	sort($keys);
	check(
		$keys === ['access_token', 'expires_in', 'refresh_token', 'token_type'],
		"{$label}: unexpected token response fields " . json_encode($keys),
	);
	check(is_string($body['access_token']) && $body['access_token'] !== '', "{$label}: missing access token");
	check($body['token_type'] === 'Bearer', "{$label}: expected Bearer token type");
	check($body['expires_in'] === 3600, "{$label}: expected 3600-second access token lifetime");
	check(is_string($body['refresh_token']) && $body['refresh_token'] !== '', "{$label}: missing refresh token");
	check($body['access_token'] !== $body['refresh_token'], "{$label}: access and refresh tokens must differ");
	return $body;
}

function checkUserinfoResponse(array $response, string $username, string $label): void {
	$body = checkJsonResponse($response, 200, $label);
	check(($response['headers']['pragma'] ?? '') === 'no-cache', "{$label}: expected Pragma: no-cache");
	check(
		$body === ['sub' => $username, 'preferred_username' => $username, 'name' => $username],
		"{$label}: unexpected userinfo body " . $response['body'],
	);
}

function parseHiddenInputs(string $html): array {
	$fields = [];
	if (!preg_match_all('/<input\b([^>]*)>/i', $html, $matches)) {
		return $fields;
	}
	foreach ($matches[1] as $attributes) {
		$map = [];
		if (preg_match_all('/([a-zA-Z0-9_-]+)\s*=\s*(["\'])(.*?)\2/s', $attributes, $attributeMatches, PREG_SET_ORDER)) {
			foreach ($attributeMatches as $attribute) {
				$map[strtolower($attribute[1])] = html_entity_decode($attribute[3], ENT_QUOTES | ENT_HTML5, 'UTF-8');
			}
		}
		if (($map['type'] ?? '') === 'hidden' && isset($map['name'])) {
			$fields[$map['name']] = $map['value'] ?? '';
		}
	}
	return $fields;
}

function parseFormHiddenInputs(string $html, string $requiredField): array {
	if (!preg_match_all('/<form\b[^>]*>(.*?)<\/form>/is', $html, $matches)) {
		throw new RuntimeException("No form containing {$requiredField} found");
	}
	foreach ($matches[1] as $formHtml) {
		if (preg_match('/\bname=(["\'])' . preg_quote($requiredField, '/') . '\1/i', $formHtml)) {
			return parseHiddenInputs($formHtml);
		}
	}
	throw new RuntimeException("No form containing {$requiredField} found");
}

function absoluteUrl(string $base, string $location): string {
	if (str_starts_with($location, 'http://') || str_starts_with($location, 'https://')) {
		return $location;
	}
	return $base . '/' . ltrim($location, '/');
}

function copyDirectory(string $source, string $destination): void {
	if (!mkdir($destination, 0700, true) && !is_dir($destination)) {
		throw new RuntimeException("Could not create {$destination}");
	}
	$iterator = new RecursiveIteratorIterator(
		new RecursiveDirectoryIterator($source, FilesystemIterator::SKIP_DOTS),
		RecursiveIteratorIterator::SELF_FIRST,
	);
	foreach ($iterator as $item) {
		$target = $destination . '/' . $iterator->getSubPathName();
		if ($item->isDir()) {
			if (!mkdir($target, 0700, true) && !is_dir($target)) {
				throw new RuntimeException("Could not create {$target}");
			}
		} elseif (!copy($item->getPathname(), $target)) {
			throw new RuntimeException("Could not copy {$item->getPathname()}");
		}
	}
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
		@chmod($item->getPathname(), 0700);
		if ($item->isDir()) {
			@rmdir($item->getPathname());
		} else {
			@unlink($item->getPathname());
		}
	}
	@chmod($directory, 0700);
	@rmdir($directory);
}
