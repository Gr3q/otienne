<?php
declare(strict_types=1);

namespace Otium\FreshrssAuth;

final class Config {
	public const REDIRECT_URI = 'otium://auth/callback';

	public static function authType(): string {
		return (string) (\FreshRSS_Context::systemConf()->auth_type ?? 'form');
	}

	public static function oidc(): ?array {
		if (!self::truthy(self::env('OIDC_ENABLED'))) {
			return null;
		}

		$metadataUrl = self::env('OIDC_PROVIDER_METADATA_URL');
		$clientId = self::env('OIDC_CLIENT_ID');
		$clientSecret = self::env('OIDC_CLIENT_SECRET');
		if ($metadataUrl === null || $clientId === null || $clientSecret === null || !self::validUrl($metadataUrl)) {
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
			'authorizationEndpoint' => $authorizationEndpoint,
			'clientId' => $config['clientId'],
			'scopes' => $config['scopes'],
			'redirectUri' => self::REDIRECT_URI,
		];
	}

	public static function validUrl(string $url): bool {
		$parts = parse_url($url);
		return is_array($parts)
			&& in_array(strtolower((string) ($parts['scheme'] ?? '')), ['http', 'https'], true)
			&& !empty($parts['host']);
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
