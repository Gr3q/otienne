<?php
declare(strict_types=1);

$directory = getenv('CALMCOLUMN_TEST_DIR');
if (!is_string($directory) || $directory === '') {
	http_response_code(500);
	exit;
}

$path = parse_url(is_string($_SERVER['REQUEST_URI'] ?? null) ? $_SERVER['REQUEST_URI'] : '/', PHP_URL_PATH);
$host = is_string($_SERVER['HTTP_HOST'] ?? null) ? $_SERVER['HTTP_HOST'] : '127.0.0.1';
$base = 'http://' . $host;
header('Content-Type: application/json; charset=UTF-8');

if ($path === '/metadata') {
	$methods = json_decode((string) file_get_contents($directory . '/methods.json'), true);
	echo json_encode([
		'issuer' => $base,
		'authorization_endpoint' => $base . '/authorize',
		'token_endpoint' => $base . '/token',
		'jwks_uri' => $base . '/jwks',
		'token_endpoint_auth_methods_supported' => is_array($methods) ? $methods : ['client_secret_basic'],
	], JSON_THROW_ON_ERROR);
	return;
}

if ($path === '/jwks') {
	readfile($directory . '/jwks.json');
	return;
}

if ($path === '/token') {
	$errorFile = $directory . '/token-error.json';
	if (is_file($errorFile)) {
		$error = json_decode((string) file_get_contents($errorFile), true);
		$status = is_array($error) && is_int($error['status'] ?? null) ? $error['status'] : 500;
		$body = is_array($error) && is_string($error['body'] ?? null) ? $error['body'] : '';
		http_response_code($status);
		echo $body;
		return;
	}
	$authorization = null;
	foreach ([
		$_SERVER['HTTP_AUTHORIZATION'] ?? null,
		$_SERVER['REDIRECT_HTTP_AUTHORIZATION'] ?? null,
	] as $candidate) {
		if (is_string($candidate) && $candidate !== '') {
			$authorization = $candidate;
			break;
		}
	}
	if ($authorization === null && function_exists('getallheaders')) {
		$headers = getallheaders();
		if (is_array($headers)) {
			foreach ($headers as $name => $value) {
				if (is_string($name) && strcasecmp($name, 'Authorization') === 0 && is_string($value)) {
					$authorization = $value;
					break;
				}
			}
		}
	}
	$body = file_get_contents('php://input');
	file_put_contents($directory . '/token-request.json', json_encode([
		'method' => $_SERVER['REQUEST_METHOD'] ?? '',
		'authorization' => $authorization,
		'content_type' => $_SERVER['CONTENT_TYPE'] ?? null,
		'body' => is_string($body) ? $body : '',
	], JSON_THROW_ON_ERROR));

	echo json_encode([
		'access_token' => 'mock-access-token',
		'token_type' => 'Bearer',
		'id_token' => trim((string) file_get_contents($directory . '/id_token.txt')),
	], JSON_THROW_ON_ERROR);
	return;
}

http_response_code(404);
