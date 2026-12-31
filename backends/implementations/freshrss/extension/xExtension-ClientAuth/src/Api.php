<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class Api {
	private const MAX_BODY_BYTES = 65_536;

	public static function handle(): void {
		header('Content-Type: application/json; charset=UTF-8');
		header('Cache-Control: no-store');
		header('X-Content-Type-Options: nosniff');
		try {
			$action = is_string($_GET['action'] ?? null) ? $_GET['action'] : '';
			$result = self::route($action);
			if ($result === null) {
				http_response_code(204);
				return;
			}
			self::respond(200, $result);
		} catch (ApiError $error) {
			self::respond($error->status, ['error' => $error->errorCode]);
		} catch (\Throwable $error) {
			\Minz_Log::warning('ClientAuth extension API failure: ' . $error::class);
			self::respond(500, ['error' => 'internal']);
		}
	}

	private static function route(string $action): ?array {
		return match ($action) {
			'metadata' => self::metadata(),
			'token' => self::token(),
			'userinfo' => self::userinfo(),
			'revoke' => self::revoke(),
			default => throw new ApiError(404, 'unsupported'),
		};
	}

	private static function metadata(): array {
		return [
			'protocol' => Config::PROTOCOL,
			'extension_version' => '0.1.0',
			'fresh_rss_version' => defined('FRESHRSS_VERSION') ? (string) FRESHRSS_VERSION : null,
			'auth_type' => Config::authType(),
			'grant_types' => Config::grants(),
			'oidc' => Config::publicOidc(),
		];
	}

	private static function token(): array {
		self::requireMethod('POST');
		$body = self::formBody();
		$grantType = self::stringValue($body, 'grant_type', true);
		$clientId = self::stringValue($body, 'client_id', true);
		Config::requireClient($clientId);

		return match ($grantType) {
			Config::GRANT_AUTHORIZATION_CODE => self::authorizationCodeGrant($clientId, $body),
			Config::GRANT_REFRESH_TOKEN => self::refreshTokenGrant($clientId, $body),
			Config::GRANT_PASSWORD => self::passwordGrant($clientId, $body),
			Config::GRANT_OIDC => self::oidcGrant($clientId, $body),
			Config::GRANT_NONE => self::noneGrant($clientId),
			default => throw new ApiError(400, 'unsupported_grant_type'),
		};
	}

	private static function authorizationCodeGrant(string $clientId, array $body): array {
		$code = self::stringValue($body, 'code', true);
		$redirectUri = self::stringValue($body, 'redirect_uri', true);
		$verifier = self::stringValue($body, 'code_verifier', true);
		if (!self::redirectAllowed($clientId, $redirectUri)) {
			throw new ApiError(400, 'invalid_request');
		}
		$record = Store::consumeCode($code, $verifier, $clientId, $redirectUri);
		if ($record === null) {
			throw new ApiError(401, 'invalid_grant');
		}
		$username = (string) $record['username'];
		self::requireEnabledForToken($username);
		return self::issueToken($username, $clientId);
	}

	private static function refreshTokenGrant(string $clientId, array $body): array {
		$refreshToken = self::stringValue($body, 'refresh_token', true);
		$issued = Store::rotateRefresh($refreshToken, $clientId);
		if ($issued === null) {
			throw new ApiError(401, 'invalid_grant');
		}
		try {
			self::requireEnabledForToken((string) $issued['username']);
		} catch (ApiError $error) {
			Store::revokeToken((string) $issued['token']);
			throw $error;
		}
		return self::tokenResponse($issued);
	}

	private static function passwordGrant(string $clientId, array $body): array {
		if (Config::authType() !== 'form') {
			throw new ApiError(409, 'auth_options_changed');
		}
		$username = self::stringValue($body, 'username', false);
		$password = self::stringValue($body, 'password', false);
		$logUsername = \FreshRSS_user_Controller::checkUsername($username) ? $username : '(invalid)';
		$config = \FreshRSS_user_Controller::checkUsername($username) && \FreshRSS_user_Controller::userExists($username)
			? \FreshRSS_UserConfiguration::getForUser($username)
			: null;
		if ($config === null || !$config->enabled || $config->passwordHash === '') {
			usleep(random_int(100, 10000));
			\Minz_Log::warning("ClientAuth extension: invalid credentials for user={$logUsername}");
			throw new ApiError(401, 'invalid_credentials');
		}
		if (!\FreshRSS_FormAuth::checkCredentials($username, $config->passwordHash, $password)) {
			\Minz_Log::warning("ClientAuth extension: password mismatch for user={$logUsername}");
			throw new ApiError(401, 'invalid_credentials');
		}
		return self::issueToken($username, $clientId);
	}

	private static function oidcGrant(string $clientId, array $body): array {
		if (Config::authType() !== 'http_auth' || Config::oidc() === null) {
			throw new ApiError(409, 'auth_options_changed');
		}
		$code = self::stringValue($body, 'code', true);
		$redirectUri = self::stringValue($body, 'redirect_uri', true);
		$verifier = self::stringValue($body, 'code_verifier', true);
		$nonce = self::stringValue($body, 'nonce', true);
		if (!self::redirectAllowed($clientId, $redirectUri)) {
			throw new ApiError(400, 'invalid_request');
		}
		$identity = Oidc::exchange($code, $verifier, $nonce, $redirectUri);
		$username = User::resolveOidcUser($identity['username'], $identity['email']);
		self::requireEnabledForToken($username);
		return self::issueToken($username, $clientId);
	}

	private static function noneGrant(string $clientId): array {
		if (Config::authType() !== 'none') {
			throw new ApiError(409, 'auth_options_changed');
		}
		$username = (string) (\FreshRSS_Context::systemConf()->default_user ?? '');
		self::requireEnabledForToken($username);
		return self::issueToken($username, $clientId);
	}

	private static function userinfo(): array {
		self::requireMethod('GET');
		$token = self::bearerToken();
		if ($token === null) {
			throw new ApiError(401, 'session_expired');
		}
		$record = Store::findToken($token);
		if ($record === null) {
			throw new ApiError(401, 'session_expired');
		}
		$username = (string) $record['username'];
		try {
			User::requireEnabled($username);
		} catch (ApiError) {
			Store::deleteToken($token);
			throw new ApiError(401, 'session_expired');
		}
		return User::identity($username);
	}

	private static function revoke(): ?array {
		self::requireMethod('POST');
		$token = self::bearerToken();
		if ($token === null) {
			$body = self::formBody();
			$token = is_string($body['token'] ?? null) && $body['token'] !== '' ? $body['token'] : null;
		}
		if ($token === null) {
			throw new ApiError(400, 'invalid_request');
		}
		Store::revokeToken($token);
		return null;
	}

	private static function requireEnabledForToken(string $username): void {
		try {
			User::requireEnabled($username);
		} catch (ApiError) {
			throw new ApiError(403, 'account_unavailable');
		}
	}

	private static function redirectAllowed(string $clientId, string $redirectUri): bool {
		return Config::redirectAllowed($clientId, $redirectUri);
	}

	private static function issueToken(string $username, string $clientId): array {
		return self::tokenResponse(Store::issueToken($username, $clientId));
	}

	private static function tokenResponse(array $issued): array {
		return [
			'access_token' => $issued['token'],
			'token_type' => 'Bearer',
			'expires_in' => $issued['expiresIn'],
			'refresh_token' => $issued['refreshToken'],
		];
	}

	private static function formBody(): array {
		$raw = file_get_contents('php://input');
		if (!is_string($raw)) {
			throw new ApiError(400, 'internal');
		}
		if (strlen($raw) > self::MAX_BODY_BYTES) {
			throw new ApiError(413, 'internal');
		}
		if (trim($raw) === '') {
			return [];
		}
		parse_str($raw, $decoded);
		if (!is_array($decoded)) {
			throw new ApiError(400, 'internal');
		}
		return $decoded;
	}

	private static function stringValue(array $body, string $key, bool $requireNonEmpty): string {
		$value = $body[$key] ?? null;
		if (!is_string($value) || ($requireNonEmpty && $value === '')) {
			throw new ApiError(400, 'invalid_request');
		}
		return $value;
	}

	private static function requireMethod(string $method): void {
		$actual = is_string($_SERVER['REQUEST_METHOD'] ?? null) ? strtoupper($_SERVER['REQUEST_METHOD']) : '';
		if ($actual !== $method) {
			throw new ApiError(405, 'unsupported');
		}
	}

	private static function bearerToken(): ?string {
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

	private static function respond(int $status, array $payload): void {
		http_response_code($status);
		echo json_encode($payload, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
	}
}
