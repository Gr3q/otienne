<?php
declare(strict_types=1);

namespace Otium\FreshrssAuth;

final class User {
	public static function identity(string $username): array {
		return [
			'userId' => $username,
			'username' => $username,
			'displayName' => $username,
		];
	}

	public static function requireEnabled(string $username): \FreshRSS_UserConfiguration {
		if (!\FreshRSS_user_Controller::checkUsername($username)) {
			throw new ApiError(401, 'session_expired');
		}
		$config = \FreshRSS_UserConfiguration::getForUser($username);
		if ($config === null || !$config->enabled) {
			throw new ApiError(401, 'session_expired');
		}
		return $config;
	}

	public static function resolveOidcUser(string $username, ?string $email): string {
		if (!\FreshRSS_user_Controller::checkUsername($username)) {
			throw new ApiError(403, 'account_unavailable');
		}
		$config = \FreshRSS_UserConfiguration::getForUser($username);
		if ($config === null) {
			if (!\FreshRSS_Context::systemConf()->http_auth_auto_register) {
				throw new ApiError(403, 'account_unavailable');
			}
			$language = \FreshRSS_Context::systemConf()->language ?? 'en';
			if (!\FreshRSS_user_Controller::createUser($username, $email, '', ['language' => $language])) {
				throw new ApiError(403, 'account_unavailable');
			}
			$config = \FreshRSS_UserConfiguration::getForUser($username);
		}
		if ($config === null || !$config->enabled) {
			throw new ApiError(403, 'account_unavailable');
		}
		return $username;
	}
}
