<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class Token {
	public static function authenticate(): ?string {
		$token = self::bearer();
		if ($token === null) {
			return null;
		}
		$record = Store::findToken($token);
		if ($record === null) {
			return null;
		}
		$username = (string) $record['username'];
		try {
			User::requireEnabled($username);
		} catch (ApiError) {
			Store::deleteToken($token);
			return null;
		}
		return $username;
	}

	public static function bearer(): ?string {
		$header = null;
		foreach ([$_SERVER['HTTP_AUTHORIZATION'] ?? null, $_SERVER['REDIRECT_HTTP_AUTHORIZATION'] ?? null] as $candidate) {
			if (is_string($candidate) && $candidate !== '') {
				$header = $candidate;
				break;
			}
		}
		if ($header === null && function_exists('getallheaders')) {
			$headers = getallheaders();
			if (is_array($headers)) {
				foreach ($headers as $name => $value) {
					if (is_string($name) && strcasecmp($name, 'Authorization') === 0 && is_string($value)) {
						$header = $value;
						break;
					}
				}
			}
		}
		if ($header === null || preg_match('/^Bearer[ \t]+([A-Za-z0-9_-]+)$/i', trim($header), $matches) !== 1) {
			return null;
		}
		return $matches[1];
	}
}
