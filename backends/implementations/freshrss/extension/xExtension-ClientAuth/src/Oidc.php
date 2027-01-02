<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

use Firebase\JWT\JWK;
use Firebase\JWT\JWT;

final class Oidc {
	public static function authorizationEndpoint(array $config): string {
		$metadata = Http::json('GET', $config['metadataUrl'], ['Accept: application/json']);
		return self::metadataUrl($metadata, 'authorization_endpoint');
	}

	public static function exchange(string $code, string $verifier, string $nonce, string $redirectUri): array {
		$config = Config::oidc();
		if ($config === null || Config::authType() !== 'http_auth') {
			throw new ApiError(409, 'auth_options_changed');
		}
		if (!Config::validRedirectUri($redirectUri)) {
			throw new ApiError(400, 'invalid_request');
		}

		$metadata = Http::json('GET', $config['metadataUrl'], ['Accept: application/json']);
		$issuer = self::metadataString($metadata, 'issuer');
		$tokenEndpoint = self::metadataUrl($metadata, 'token_endpoint');
		$jwksUri = self::metadataUrl($metadata, 'jwks_uri');

		$form = [
			'grant_type' => 'authorization_code',
			'code' => $code,
			'redirect_uri' => $redirectUri,
			'code_verifier' => $verifier,
		];
		$methods = $metadata['token_endpoint_auth_methods_supported'] ?? ['client_secret_basic'];
		$method = is_array($methods) && in_array('client_secret_post', $methods, true) && !in_array('client_secret_basic', $methods, true)
			? 'client_secret_post'
			: 'client_secret_basic';
		$headers = [
			'Accept: application/json',
			'Content-Type: application/x-www-form-urlencoded',
		];
		if ($method === 'client_secret_post') {
			$form['client_id'] = $config['clientId'];
			$form['client_secret'] = $config['clientSecret'];
		} else {
			$headers[] = 'Authorization: Basic ' . base64_encode(urlencode($config['clientId']) . ':' . urlencode($config['clientSecret']));
		}

		$response = Http::request(
			'POST',
			$tokenEndpoint,
			$headers,
			http_build_query($form, '', '&', PHP_QUERY_RFC3986),
		);
		if ($response['status'] !== 200) {
			throw self::tokenEndpointError($response['status'], $response['body']);
		}
		try {
			$tokens = json_decode($response['body'], true, 64, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new ApiError(502, 'network_failure');
		}
		$idToken = is_array($tokens) ? ($tokens['id_token'] ?? null) : null;
		if (!is_string($idToken) || $idToken === '') {
			throw new ApiError(502, 'network_failure');
		}

		$jwks = Http::json('GET', $jwksUri, ['Accept: application/json']);
		$keys = self::jwksKeys($jwks);
		$claims = self::validateIdToken($idToken, $keys, $issuer, $config['clientId'], $nonce);
		$claimValue = $claims->{$config['claim']} ?? null;
		if (!is_string($claimValue) || trim($claimValue) === '') {
			throw new ApiError(403, 'account_unavailable');
		}
		$email = isset($claims->email) && is_string($claims->email) && filter_var($claims->email, FILTER_VALIDATE_EMAIL) !== false
			? $claims->email
			: null;

		return ['username' => trim($claimValue), 'email' => $email];
	}

	private static function jwksKeys(array $jwks): array {
		$keys = $jwks['keys'] ?? null;
		if (!is_array($keys) || !array_is_list($keys) || $keys === []) {
			throw new ApiError(502, 'network_failure');
		}
		foreach ($keys as $jwk) {
			if (!is_array($jwk)) {
				throw new ApiError(502, 'network_failure');
			}
		}
		return $keys;
	}

	private static function validateIdToken(string $idToken, array $keys, string $issuer, string $clientId, string $nonce): \stdClass {
		$parts = explode('.', $idToken);
		if (count($parts) !== 3) {
			throw new ApiError(400, 'invalid_grant');
		}
		try {
			$header = json_decode(JWT::urlsafeB64Decode($parts[0]), true, 16, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new ApiError(400, 'invalid_grant');
		}
		$alg = is_array($header) ? ($header['alg'] ?? null) : null;
		$allowedAlgorithms = ['RS256', 'RS384', 'RS512', 'ES256', 'ES384', 'EdDSA'];
		if (!is_string($alg) || !in_array($alg, $allowedAlgorithms, true)) {
			throw new ApiError(400, 'invalid_grant');
		}
		$keyId = is_string($header['kid'] ?? null) ? $header['kid'] : null;
		$key = null;
		foreach ($keys as $jwk) {
			if ($keyId !== null && (!isset($jwk['kid']) || $jwk['kid'] !== $keyId)) {
				continue;
			}
			try {
				$candidate = JWK::parseKey($jwk, $alg);
			} catch (\Throwable) {
				continue;
			}
			if ($candidate !== null) {
				$key = $candidate;
				break;
			}
		}
		if ($key === null) {
			throw new ApiError(400, 'invalid_grant');
		}

		try {
			JWT::$leeway = 60;
			$claims = JWT::decode($idToken, $key);
		} catch (\Throwable) {
			throw new ApiError(400, 'invalid_grant');
		}

		if (!isset($claims->iss) || !is_string($claims->iss) || !hash_equals($issuer, $claims->iss)) {
			throw new ApiError(400, 'invalid_grant');
		}
		$audience = $claims->aud ?? null;
		$audiences = is_string($audience) ? [$audience] : (is_array($audience) ? $audience : []);
		if (!in_array($clientId, $audiences, true)) {
			throw new ApiError(400, 'invalid_grant');
		}
		if (count($audiences) > 1 && (!isset($claims->azp) || !is_string($claims->azp) || !hash_equals($clientId, $claims->azp))) {
			throw new ApiError(400, 'invalid_grant');
		}
		if (!isset($claims->nonce) || !is_string($claims->nonce) || !hash_equals($nonce, $claims->nonce)) {
			throw new ApiError(400, 'invalid_grant');
		}
		if (!isset($claims->sub) || !is_string($claims->sub) || $claims->sub === '') {
			throw new ApiError(400, 'invalid_grant');
		}

		return $claims;
	}

	private static function tokenEndpointError(int $status, string $body): ApiError {
		$providerError = null;
		try {
			$decoded = json_decode($body, true, 64, JSON_THROW_ON_ERROR);
			if (is_array($decoded) && is_string($decoded['error'] ?? null)) {
				$providerError = strtolower($decoded['error']);
			}
		} catch (\Throwable) {
			$providerError = null;
		}
		if ($status >= 400 && $status < 500) {
			if (in_array($providerError, ['invalid_grant', 'access_denied'], true)) {
				return new ApiError(400, 'invalid_grant');
			}
			if ($providerError !== null && $providerError !== '') {
				return new ApiError(400, 'unsupported');
			}
		}
		return new ApiError(502, 'network_failure');
	}

	private static function metadataString(array $metadata, string $key): string {
		$value = $metadata[$key] ?? null;
		if (!is_string($value) || $value === '') {
			throw new ApiError(502, 'network_failure');
		}
		return $value;
	}

	private static function metadataUrl(array $metadata, string $key): string {
		$value = self::metadataString($metadata, $key);
		if (!Config::validHttpUrl($value)) {
			throw new ApiError(502, 'network_failure');
		}
		return $value;
	}
}
