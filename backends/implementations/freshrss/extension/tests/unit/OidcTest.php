<?php
declare(strict_types=1);

require_once __DIR__ . '/bootstrap.php';

use Firebase\JWT\JWT;
use FreshRssClientAuth\ApiError;
use FreshRssClientAuth\Oidc;

$oidcDirectory = sys_get_temp_dir() . '/calmcolumn-oidc-' . bin2hex(random_bytes(8));
if (!mkdir($oidcDirectory, 0700, true)) {
	throw new RuntimeException('Could not create temp OIDC directory');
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

$oidcServer = startPhpServer(__DIR__ . '/../fixtures/oidc-router.php', [
	'CALMCOLUMN_TEST_DIR' => $oidcDirectory,
]);
$oidcClientId = 'client:id+with/% space';
$oidcClientSecret = 'secret:with+slash/% space';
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
	$identity = Oidc::exchange('auth-code-1', $oidcVerifier, 'nonce-basic', TEST_REDIRECT_URI);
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
	check(($basicBody['redirect_uri'] ?? '') === TEST_REDIRECT_URI, 'OIDC token redirect URI');
	check(($basicBody['code_verifier'] ?? '') === $oidcVerifier, 'OIDC token verifier');
	check(!isset($basicBody['client_secret']), 'OIDC Basic auth keeps secret out of body');

	file_put_contents($oidcDirectory . '/methods.json', json_encode(['client_secret_post'], JSON_THROW_ON_ERROR));
	$writeIdToken('nonce-post');
	$postIdentity = Oidc::exchange('auth-code-2', $oidcVerifier, 'nonce-post', TEST_REDIRECT_URI);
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
		Oidc::exchange('auth-code-3', $oidcVerifier, 'expected-nonce', TEST_REDIRECT_URI);
		check(false, 'OIDC token with wrong nonce rejected');
	} catch (ApiError $error) {
		check($error->status === 400 && $error->errorCode === 'invalid_grant', 'OIDC nonce error');
	}

	$tokenErrorFile = $oidcDirectory . '/token-error.json';
	file_put_contents($tokenErrorFile, json_encode([
		'status' => 503,
		'body' => '{"error":"temporarily_unavailable"}',
	], JSON_THROW_ON_ERROR));
	try {
		Oidc::exchange('auth-code-4', $oidcVerifier, 'nonce-basic', TEST_REDIRECT_URI);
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
		Oidc::exchange('auth-code-5', $oidcVerifier, 'nonce-basic', TEST_REDIRECT_URI);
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
		Oidc::exchange('auth-code-6', $oidcVerifier, 'nonce-basic', TEST_REDIRECT_URI);
		check(false, 'OIDC invalid grant rejected');
	} catch (ApiError $error) {
		check(
			$error->status === 400 && $error->errorCode === 'invalid_grant',
			'OIDC invalid grant stays denied',
		);
	}

	file_put_contents($tokenErrorFile, json_encode([
		'status' => 200,
		'body' => '{"token_type":"Bearer"}',
	], JSON_THROW_ON_ERROR));
	try {
		Oidc::exchange('auth-code-7', $oidcVerifier, 'nonce-basic', TEST_REDIRECT_URI);
		check(false, 'OIDC response missing id_token rejected');
	} catch (ApiError $error) {
		check(
			$error->status === 502 && $error->errorCode === 'network_failure',
			'OIDC response missing id_token maps to network failure',
		);
	}
	@unlink($tokenErrorFile);

	$jwksFile = $oidcDirectory . '/jwks.json';
	$originalJwks = (string) file_get_contents($jwksFile);
	$writeIdToken('nonce-basic');
	foreach ([
		'missing keys' => '{}',
		'non-list keys' => '{"keys":"bad"}',
		'empty keys' => '{"keys":[]}',
		'non-object key' => '{"keys":["bad"]}',
	] as $label => $jwksBody) {
		file_put_contents($jwksFile, $jwksBody);
		try {
			Oidc::exchange('auth-code-jwks', $oidcVerifier, 'nonce-basic', TEST_REDIRECT_URI);
			check(false, "OIDC {$label} rejected");
		} catch (ApiError $error) {
			check(
				$error->status === 502 && $error->errorCode === 'network_failure',
				"OIDC {$label} maps to network failure",
			);
		}
	}
	file_put_contents($jwksFile, $originalJwks);
	$noMatchingKeyJwks = json_decode($originalJwks, true);
	check(is_array($noMatchingKeyJwks), 'original JWKS decodes');
	$noMatchingKeyJwks['keys'][0]['kid'] = 'other-key';
	file_put_contents($jwksFile, json_encode($noMatchingKeyJwks, JSON_THROW_ON_ERROR));
	try {
		Oidc::exchange('auth-code-no-key', $oidcVerifier, 'nonce-basic', TEST_REDIRECT_URI);
		check(false, 'OIDC unknown signing key rejected');
	} catch (ApiError $error) {
		check(
			$error->status === 400 && $error->errorCode === 'invalid_grant',
			'OIDC unknown signing key maps to invalid grant',
		);
	}
	file_put_contents($jwksFile, $originalJwks);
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
