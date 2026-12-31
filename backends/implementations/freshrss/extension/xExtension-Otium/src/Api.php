<?php
declare(strict_types=1);

namespace Otium\FreshrssAuth;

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
			\Minz_Log::warning('Otium extension API failure: ' . $error::class);
			self::respond(500, ['error' => 'internal']);
		}
	}

	private static function route(string $action): ?array {
		return match ($action) {
			'metadata' => self::metadata(),
			'auth/credentials' => self::credentials(),
			'auth/none' => self::none(),
			'auth/oidc/exchange' => self::oidcExchange(),
			'auth/code/exchange' => self::codeExchange(),
			'session' => self::session(),
			'sign-out' => self::signOut(),
			default => throw new ApiError(404, 'unsupported'),
		};
	}

	private static function metadata(): array {
		return [
			'protocol' => 1,
			'extensionVersion' => '0.1.0',
			'freshRssVersion' => defined('FRESHRSS_VERSION') ? (string) FRESHRSS_VERSION : null,
			'authType' => Config::authType(),
			'oidc' => Config::publicOidc(),
		];
	}

	private static function credentials(): array {
		self::requireMethod('POST');
		if (Config::authType() !== 'form') {
			throw new ApiError(409, 'auth_options_changed');
		}
		$body = self::jsonBody();
		$username = self::stringValue($body, 'username', false);
		$password = self::stringValue($body, 'password', false);
		$logUsername = \FreshRSS_user_Controller::checkUsername($username) ? $username : '(invalid)';
		$config = \FreshRSS_user_Controller::checkUsername($username) && \FreshRSS_user_Controller::userExists($username)
			? \FreshRSS_UserConfiguration::getForUser($username)
			: null;
		if ($config === null || !$config->enabled || $config->passwordHash === '') {
			usleep(random_int(100, 10000));
			\Minz_Log::warning("Otium extension: invalid credentials for user={$logUsername}");
			throw new ApiError(401, 'invalid_credentials');
		}
		if (!\FreshRSS_FormAuth::checkCredentials($username, $config->passwordHash, $password)) {
			\Minz_Log::warning("Otium extension: password mismatch for user={$logUsername}");
			throw new ApiError(401, 'invalid_credentials');
		}
		return self::issueSession($username);
	}

	private static function none(): array {
		self::requireMethod('POST');
		if (Config::authType() !== 'none') {
			throw new ApiError(409, 'auth_options_changed');
		}
		$username = (string) (\FreshRSS_Context::systemConf()->default_user ?? '');
		try {
			User::requireEnabled($username);
		} catch (ApiError) {
			throw new ApiError(403, 'account_unavailable');
		}
		return self::issueSession($username);
	}

	private static function oidcExchange(): array {
		self::requireMethod('POST');
		$body = self::jsonBody();
		$code = self::stringValue($body, 'code', true);
		$verifier = self::stringValue($body, 'codeVerifier', true);
		$nonce = self::stringValue($body, 'nonce', true);
		$redirectUri = self::stringValue($body, 'redirectUri', true);
		$identity = Oidc::exchange($code, $verifier, $nonce, $redirectUri);
		$username = User::resolveOidcUser($identity['username'], $identity['email']);
		return self::issueSession($username);
	}

	private static function codeExchange(): array {
		self::requireMethod('POST');
		$body = self::jsonBody();
		$code = self::stringValue($body, 'code', true);
		$verifier = self::stringValue($body, 'codeVerifier', true);
		$record = Store::consumeCode($code, $verifier);
		if ($record === null) {
			throw new ApiError(401, 'denied');
		}
		$username = (string) $record['username'];
		try {
			User::requireEnabled($username);
		} catch (ApiError) {
			throw new ApiError(403, 'account_unavailable');
		}
		return self::issueSession($username);
	}

	private static function session(): array {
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
		return [
			'user' => User::identity($username),
			'expiresAt' => (int) $record['expires'],
		];
	}

	private static function signOut(): array|null {
		self::requireMethod('POST');
		$token = self::bearerToken();
		if ($token !== null) {
			Store::deleteToken($token);
		}
		return null;
	}

	private static function issueSession(string $username): array {
		$issued = Store::issueToken($username);
		return [
			'token' => $issued['token'],
			'expiresAt' => $issued['expiresAt'],
			'user' => User::identity($username),
		];
	}

	private static function jsonBody(): array {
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
		try {
			$decoded = json_decode($raw, true, 64, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new ApiError(400, 'internal');
		}
		if (!is_array($decoded)) {
			throw new ApiError(400, 'internal');
		}
		return $decoded;
	}

	private static function stringValue(array $body, string $key, bool $requireNonEmpty): string {
		$value = $body[$key] ?? null;
		if (!is_string($value) || ($requireNonEmpty && $value === '')) {
			throw new ApiError(400, 'internal');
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
