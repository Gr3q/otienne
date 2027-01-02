<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class Config {
	public const PROTOCOL = 3;
	public const GRANT_AUTHORIZATION_CODE = 'authorization_code';
	public const GRANT_REFRESH_TOKEN = 'refresh_token';
	public const GRANT_OIDC = 'urn:freshrss:client-auth:oidc';
	public const GRANT_NONE = 'urn:freshrss:client-auth:none';

	public static function authType(): string {
		return (string) (\FreshRSS_Context::systemConf()->auth_type ?? 'form');
	}

	public static function extensionVersion(): string {
		$raw = @file_get_contents(dirname(__DIR__) . '/metadata.json');
		if (!is_string($raw) || $raw === '') {
			throw new ApiError(500, 'internal');
		}
		try {
			$decoded = json_decode($raw, true, 8, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new ApiError(500, 'internal');
		}
		$version = is_array($decoded) ? ($decoded['version'] ?? null) : null;
		if (!is_string($version) || $version === '') {
			throw new ApiError(500, 'internal');
		}
		return $version;
	}

	public static function grants(): array {
		return [
			self::GRANT_AUTHORIZATION_CODE,
			self::GRANT_REFRESH_TOKEN,
			self::GRANT_OIDC,
			self::GRANT_NONE,
		];
	}

	public static function oidc(): ?array {
		if (!self::truthy(self::env('OIDC_ENABLED'))) {
			return null;
		}

		$metadataUrl = self::env('OIDC_PROVIDER_METADATA_URL');
		$clientId = self::env('OIDC_CLIENT_ID');
		$clientSecret = self::env('OIDC_CLIENT_SECRET');
		if ($metadataUrl === null || $clientId === null || $clientSecret === null || !self::validHttpUrl($metadataUrl)) {
			return null;
		}

		$scopeValue = str_replace(':', ' ', self::env('OIDC_SCOPES') ?? 'openid');
		$scopes = array_values(array_filter(preg_split('/\s+/', trim($scopeValue)) ?: [], static fn (string $scope): bool => $scope !== ''));
		if ($scopes === []) {
			$scopes = ['openid'];
		}

		$claim = trim(self::env('OIDC_REMOTE_USER_CLAIM') ?? 'preferred_username');
		if ($claim === '') {
			$claim = 'preferred_username';
		}

		return [
			'metadataUrl' => $metadataUrl,
			'clientId' => $clientId,
			'clientSecret' => $clientSecret,
			'scopes' => $scopes,
			'claim' => $claim,
		];
	}

	public static function publicOidc(): ?array {
		$config = self::oidc();
		if ($config === null || self::authType() !== 'http_auth') {
			return null;
		}
		try {
			$authorizationEndpoint = Oidc::authorizationEndpoint($config);
		} catch (ApiError) {
			return null;
		}

		return [
			'authorization_endpoint' => $authorizationEndpoint,
			'client_id' => $config['clientId'],
			'scopes' => $config['scopes'],
		];
	}

	public static function requireClient(string $clientId): array {
		$client = self::client($clientId);
		if ($client === null) {
			throw new ApiError(400, 'invalid_client');
		}
		return $client;
	}

	public static function client(string $clientId): ?array {
		$clients = self::clients();
		$client = $clients[$clientId] ?? null;
		return is_array($client) ? $client : null;
	}

	public static function redirectAllowed(string $clientId, string $redirectUri): bool {
		$client = self::client($clientId);
		if ($client === null) {
			return false;
		}
		return in_array($redirectUri, $client['redirectUris'], true);
	}

	public static function clients(): array {
		$raw = self::env('CLIENT_AUTH_CLIENTS');
		if ($raw === null) {
			return [];
		}
		try {
			$decoded = json_decode($raw, true, 64, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new ApiError(500, 'internal');
		}
		if (!is_array($decoded)) {
			throw new ApiError(500, 'internal');
		}

		$clients = [];
		foreach ($decoded as $clientId => $client) {
			if (!is_string($clientId)
				|| preg_match('/^[A-Za-z0-9._-]{1,128}$/D', $clientId) !== 1
				|| !is_array($client)) {
				throw new ApiError(500, 'internal');
			}
			$uris = $client['redirectUris'] ?? null;
			if (!is_array($uris)) {
				throw new ApiError(500, 'internal');
			}
			$validated = [];
			foreach ($uris as $uri) {
				if (!is_string($uri) || !self::validRedirectUri($uri)) {
					throw new ApiError(500, 'internal');
				}
				$validated[] = $uri;
			}
			if ($validated === []) {
				continue;
			}
			$name = $client['name'] ?? $clientId;
			if (!is_string($name)
				|| trim($name) === ''
				|| strlen($name) > 120
				|| preg_match('/[\x00-\x1F\x7F]/', $name) === 1) {
				throw new ApiError(500, 'internal');
			}
			$clients[$clientId] = ['name' => trim($name), 'redirectUris' => $validated];
		}
		return $clients;
	}

	public static function validRedirectUri(string $uri): bool {
		if ($uri === '' || preg_match('/[\x00-\x1F\x7F\s]/', $uri) === 1) {
			return false;
		}
		$parts = parse_url($uri);
		if (!is_array($parts)) {
			return false;
		}
		$scheme = strtolower((string) ($parts['scheme'] ?? ''));
		if ($scheme === '' || preg_match('/^[a-z][a-z0-9+.-]*$/D', $scheme) !== 1) {
			return false;
		}
		if (isset($parts['fragment']) || isset($parts['user']) || isset($parts['pass'])) {
			return false;
		}
		if ($scheme === 'http' || $scheme === 'https') {
			return !empty($parts['host']);
		}
		return !empty($parts['host']) || (isset($parts['path']) && $parts['path'] !== '');
	}

	public static function validHttpUrl(string $url): bool {
		$parts = parse_url($url);
		if (!is_array($parts) || empty($parts['host'])) {
			return false;
		}
		$scheme = strtolower((string) ($parts['scheme'] ?? ''));
		if ($scheme === 'https') {
			return true;
		}
		return $scheme === 'http' && self::isLoopbackHost((string) $parts['host']);
	}

	private static function isLoopbackHost(string $host): bool {
		$host = strtolower(trim($host, '[]'));
		if ($host === 'localhost' || str_ends_with($host, '.localhost')) {
			return true;
		}
		if (filter_var($host, FILTER_VALIDATE_IP, FILTER_FLAG_IPV4) !== false) {
			return str_starts_with($host, '127.');
		}
		if (filter_var($host, FILTER_VALIDATE_IP, FILTER_FLAG_IPV6) !== false) {
			return $host === '::1' || $host === '0:0:0:0:0:0:0:1';
		}
		return false;
	}

	private static function env(string $name): ?string {
		foreach ([getenv($name), $_SERVER[$name] ?? null, $_ENV[$name] ?? null] as $value) {
			if (is_string($value) && $value !== '') {
				return $value;
			}
		}

		$file = getenv($name . '_FILE');
		if (!is_string($file) || $file === '' || !is_file($file) || !is_readable($file)) {
			return null;
		}
		$value = file_get_contents($file);
		if (!is_string($value)) {
			return null;
		}
		$value = rtrim($value, "\r\n");
		return $value === '' ? null : $value;
	}

	private static function truthy(?string $value): bool {
		if ($value === null) {
			return false;
		}
		return in_array(strtolower(trim($value)), ['1', 'true', 'yes', 'on'], true);
	}
}
