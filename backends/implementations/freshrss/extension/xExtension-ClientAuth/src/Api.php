<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class Api {
	private const MAX_BODY_BYTES = 65_536;
	private const EXTENSION = 'ClientAuth';
	private const ACTIONS = ['metadata', 'token', 'userinfo', 'revoke'];

	public static function handle(): void {
		try {
			$action = self::route();
			$result = self::dispatch($action);
			if ($result === null) {
				self::respondEmpty(200);
				return;
			}
			self::respondJson(200, $result);
		} catch (ApiError $error) {
			self::respondError($error);
		} catch (\Throwable $error) {
			\Minz_Log::warning('ClientAuth extension API failure: ' . $error::class);
			self::respondError(new ApiError(500, 'internal'));
		}
	}

	private static function route(): string {
		$path = self::requestPath();
		$normalized = preg_replace('%^(/api)?(/misc\.php)?%', '', $path);
		if (!is_string($normalized) || !str_starts_with($normalized, '/')) {
			throw new ApiError(404, 'unsupported');
		}
		$parts = explode('/', substr($normalized, 1));
		if (count($parts) !== 2 || $parts[0] !== self::EXTENSION) {
			throw new ApiError(404, 'unsupported');
		}
		$action = $parts[1];
		if (!in_array($action, self::ACTIONS, true)) {
			throw new ApiError(404, 'unsupported');
		}
		return $action;
	}

	private static function requestPath(): string {
		$scriptName = $_SERVER['SCRIPT_NAME'] ?? null;
		foreach ([$_SERVER['PATH_INFO'] ?? null, $_SERVER['ORIG_PATH_INFO'] ?? null] as $pathInfo) {
			if (is_string($pathInfo) && $pathInfo !== '' && $pathInfo !== $scriptName) {
				return rawurldecode($pathInfo);
			}
		}

		$requestUri = $_SERVER['REQUEST_URI'] ?? null;
		$path = is_string($requestUri) ? parse_url($requestUri, PHP_URL_PATH) : null;
		if (!is_string($path)) {
			return '';
		}
		$path = rawurldecode($path);
		if (is_string($scriptName) && $scriptName !== '' && str_starts_with($path, $scriptName)) {
			return substr($path, strlen($scriptName));
		}
		$marker = '/api/misc.php';
		$position = strpos($path, $marker);
		if ($position !== false) {
			return substr($path, $position + strlen($marker));
		}
		return $path;
	}

	private static function dispatch(string $action): ?array {
		return match ($action) {
			'metadata' => self::metadata(),
			'token' => self::token(),
			'userinfo' => self::userinfo(),
			'revoke' => self::revoke(),
			default => throw new ApiError(404, 'unsupported'),
		};
	}

	private static function metadata(): array {
		self::requireMethod('GET');
		return [
			'protocol' => Config::PROTOCOL,
			'extension_version' => Config::extensionVersion(),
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
			throw new ApiError(400, 'invalid_grant');
		}
		$username = (string) $record['username'];
		self::requireEnabledForToken($username);
		return self::issueToken($username, $clientId);
	}

	private static function refreshTokenGrant(string $clientId, array $body): array {
		$refreshToken = self::stringValue($body, 'refresh_token', true);
		$issued = Store::rotateRefresh($refreshToken, $clientId);
		if ($issued === null) {
			throw new ApiError(400, 'invalid_grant');
		}
		try {
			self::requireEnabledForToken((string) $issued['username']);
		} catch (ApiError $error) {
			Store::revokeToken((string) $issued['token']);
			throw $error;
		}
		return self::tokenResponse($issued);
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
		$username = Token::authenticate();
		if ($username === null) {
			throw new ApiError(401, 'session_expired', ['WWW-Authenticate' => 'Bearer']);
		}
		return User::identity($username);
	}

	private static function revoke(): ?array {
		self::requireMethod('POST');
		if (Token::hasBearerCredential()) {
			$token = Token::bearer();
			if ($token !== null) {
				Store::revokeToken($token);
			}
			return null;
		}
		$body = self::formBody();
		$token = $body['token'] ?? null;
		if (!is_string($token) || $token === '') {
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
		self::requireFormContentType();
		parse_str($raw, $decoded);
		if (!is_array($decoded)) {
			throw new ApiError(400, 'internal');
		}
		return $decoded;
	}

	private static function requireFormContentType(): void {
		$contentType = $_SERVER['CONTENT_TYPE'] ?? $_SERVER['HTTP_CONTENT_TYPE'] ?? null;
		if (!is_string($contentType)) {
			throw new ApiError(400, 'invalid_request');
		}
		$mediaType = strtolower(trim(explode(';', $contentType, 2)[0]));
		if ($mediaType !== 'application/x-www-form-urlencoded') {
			throw new ApiError(400, 'invalid_request');
		}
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
			throw new ApiError(405, 'unsupported', ['Allow' => $method]);
		}
	}

	private static function respondJson(int $status, array $payload): void {
		http_response_code($status);
		self::sendCommonHeaders();
		header('Content-Type: application/json; charset=UTF-8');
		echo json_encode($payload, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
	}

	private static function respondError(ApiError $error): void {
		http_response_code($error->status);
		self::sendCommonHeaders();
		foreach ($error->headers as $name => $value) {
			header($name . ': ' . $value);
		}
		header('Content-Type: application/json; charset=UTF-8');
		echo json_encode(['error' => $error->errorCode], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
	}

	private static function respondEmpty(int $status): void {
		ini_set('default_mimetype', '');
		http_response_code($status);
		self::sendCommonHeaders();
	}

	private static function sendCommonHeaders(): void {
		header('Cache-Control: no-store');
		header('Pragma: no-cache');
		header('X-Content-Type-Options: nosniff');
	}
}
