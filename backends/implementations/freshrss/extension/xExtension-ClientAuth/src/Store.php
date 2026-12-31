<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class Store {
	private const ACCESS_TOKEN_TTL_SECONDS = 3_600;
	private const REFRESH_TOKEN_TTL_SECONDS = 2_592_000;
	private const CODE_TTL_SECONDS = 120;

	public static function issueToken(string $username, string $clientId): array {
		$accessToken = self::randomValue();
		$refreshToken = self::randomValue();
		$now = time();
		$accessExpires = $now + self::ACCESS_TOKEN_TTL_SECONDS;
		$refreshExpires = $now + self::REFRESH_TOKEN_TTL_SECONDS;
		$accessHash = hash('sha256', $accessToken);
		$refreshHash = hash('sha256', $refreshToken);
		self::write(self::tokenName($accessHash), [
			'username' => $username,
			'clientId' => $clientId,
			'refreshHash' => $refreshHash,
			'created' => $now,
			'expires' => $accessExpires,
		]);
		self::write(self::refreshName($refreshHash), [
			'username' => $username,
			'clientId' => $clientId,
			'accessHash' => $accessHash,
			'created' => $now,
			'expires' => $refreshExpires,
		]);
		return [
			'token' => $accessToken,
			'refreshToken' => $refreshToken,
			'expiresAt' => $accessExpires,
			'expiresIn' => self::ACCESS_TOKEN_TTL_SECONDS,
			'username' => $username,
		];
	}

	public static function findToken(string $token): ?array {
		if (!self::validValue($token, 32, 128)) {
			return null;
		}
		$path = self::directory() . '/' . self::tokenName(hash('sha256', $token));
		$record = self::readPath($path);
		if ($record === null) {
			return null;
		}
		if (!isset($record['username'], $record['expires'])
			|| !is_string($record['username'])
			|| !is_int($record['expires'])) {
			return null;
		}
		if ($record['expires'] <= time()) {
			return null;
		}
		return $record;
	}

	public static function deleteToken(string $token): void {
		if (!self::validValue($token, 32, 128)) {
			return;
		}
		$accessHash = hash('sha256', $token);
		$accessPath = self::directory() . '/' . self::tokenName($accessHash);
		$record = self::readPath($accessPath);
		if ($record !== null && is_string($record['refreshHash'] ?? null)) {
			@unlink(self::directory() . '/' . self::refreshName($record['refreshHash']));
		}
		@unlink($accessPath);
	}

	public static function deleteRefreshToken(string $token): void {
		if (!self::validValue($token, 32, 128)) {
			return;
		}
		$refreshHash = hash('sha256', $token);
		$refreshPath = self::directory() . '/' . self::refreshName($refreshHash);
		$record = self::readPath($refreshPath);
		if ($record !== null && is_string($record['accessHash'] ?? null)) {
			@unlink(self::directory() . '/' . self::tokenName($record['accessHash']));
		}
		@unlink($refreshPath);
	}

	public static function revokeToken(string $token): void {
		if (!self::validValue($token, 32, 128)) {
			return;
		}
		$hash = hash('sha256', $token);
		$directory = self::directory();
		if (is_file($directory . '/' . self::tokenName($hash))) {
			self::deleteToken($token);
			return;
		}
		if (is_file($directory . '/' . self::refreshName($hash))) {
			self::deleteRefreshToken($token);
		}
	}

	public static function rotateRefresh(string $refreshToken, string $clientId): ?array {
		if (!self::validValue($refreshToken, 32, 128) || $clientId === '') {
			return null;
		}
		$refreshHash = hash('sha256', $refreshToken);
		$path = self::directory() . '/' . self::refreshName($refreshHash);
		$handle = @fopen($path, 'r+');
		if ($handle === false) {
			return null;
		}

		try {
			if (!flock($handle, LOCK_EX)) {
				return null;
			}
			$raw = stream_get_contents($handle);
			$record = is_string($raw) && $raw !== '' ? json_decode($raw, true) : null;
			if (!is_array($record)) {
				ftruncate($handle, 0);
				@unlink($path);
				return null;
			}
			$username = $record['username'] ?? null;
			$recordClientId = $record['clientId'] ?? null;
			$accessHash = $record['accessHash'] ?? null;
			$expires = $record['expires'] ?? null;
			if (!is_string($username)
				|| !is_string($recordClientId)
				|| !is_string($accessHash)
				|| !is_int($expires)) {
				ftruncate($handle, 0);
				@unlink($path);
				return null;
			}
			if (!hash_equals($recordClientId, $clientId) || $expires <= time()) {
				if ($expires <= time()) {
					ftruncate($handle, 0);
					@unlink($path);
					@unlink(self::directory() . '/' . self::tokenName($accessHash));
				}
				return null;
			}
			ftruncate($handle, 0);
			fflush($handle);
			@unlink($path);
			@unlink(self::directory() . '/' . self::tokenName($accessHash));
			return self::issueToken($username, $clientId);
		} finally {
			flock($handle, LOCK_UN);
			fclose($handle);
		}
	}

	public static function createCode(string $username, string $clientId, string $challenge, string $redirectUri): string {
		$code = self::randomValue();
		self::write(self::codeName($code), [
			'username' => $username,
			'clientId' => $clientId,
			'challenge' => $challenge,
			'redirectUri' => $redirectUri,
			'expires' => time() + self::CODE_TTL_SECONDS,
		]);
		return $code;
	}

	public static function consumeCode(string $code, string $verifier, string $clientId, string $redirectUri): ?array {
		if (!self::validValue($code, 32, 128)
			|| !self::validValue($verifier, 43, 128)
			|| $clientId === ''
			|| $redirectUri === '') {
			return null;
		}
		$path = self::directory() . '/' . self::codeName($code);
		$handle = @fopen($path, 'r+');
		if ($handle === false) {
			return null;
		}

		try {
			if (!flock($handle, LOCK_EX)) {
				return null;
			}
			$raw = stream_get_contents($handle);
			$record = is_string($raw) && $raw !== '' ? json_decode($raw, true) : null;
			if (!is_array($record)) {
				ftruncate($handle, 0);
				@unlink($path);
				return null;
			}
			$expires = $record['expires'] ?? null;
			$challenge = $record['challenge'] ?? null;
			$username = $record['username'] ?? null;
			$recordClientId = $record['clientId'] ?? null;
			$recordRedirectUri = $record['redirectUri'] ?? null;
			if (!is_int($expires)
				|| !is_string($challenge)
				|| !is_string($username)
				|| !is_string($recordClientId)
				|| !is_string($recordRedirectUri)) {
				ftruncate($handle, 0);
				@unlink($path);
				return null;
			}
			if ($expires <= time()
				|| !hash_equals($recordClientId, $clientId)
				|| !hash_equals($recordRedirectUri, $redirectUri)
				|| !hash_equals($challenge, self::challenge($verifier))) {
				ftruncate($handle, 0);
				@unlink($path);
				return null;
			}
			ftruncate($handle, 0);
			fflush($handle);
			@unlink($path);
			return $record;
		} finally {
			flock($handle, LOCK_UN);
			fclose($handle);
		}
	}

	public static function challenge(string $verifier): string {
		return self::base64Url(hash('sha256', $verifier, true));
	}

	private static function directory(): string {
		$directory = DATA_PATH . '/extensions-data/ClientAuth';
		if (!is_dir($directory)) {
			@mkdir($directory, 0700, true);
		}
		if (!is_dir($directory) || !is_writable($directory)) {
			throw new ApiError(500, 'internal');
		}
		return $directory;
	}

	private static function tokenName(string $hash): string {
		return 'token-' . $hash . '.json';
	}

	private static function refreshName(string $hash): string {
		return 'refresh-' . $hash . '.json';
	}

	private static function codeName(string $code): string {
		return 'code-' . hash('sha256', $code) . '.json';
	}

	private static function write(string $name, array $record): void {
		$directory = self::directory();
		$temp = tempnam($directory, '.tmp-');
		if ($temp === false) {
			throw new ApiError(500, 'internal');
		}
		try {
			$json = json_encode($record, JSON_THROW_ON_ERROR);
			if (file_put_contents($temp, $json, LOCK_EX) === false) {
				throw new ApiError(500, 'internal');
			}
			@chmod($temp, 0600);
			if (!@rename($temp, $directory . '/' . $name)) {
				throw new ApiError(500, 'internal');
			}
		} finally {
			if (is_file($temp)) {
				@unlink($temp);
			}
		}
	}

	private static function readPath(string $path): ?array {
		if (!is_file($path)) {
			return null;
		}
		$raw = @file_get_contents($path);
		if (!is_string($raw) || $raw === '') {
			return null;
		}
		$record = json_decode($raw, true);
		return is_array($record) ? $record : null;
	}

	private static function randomValue(): string {
		return self::base64Url(random_bytes(32));
	}

	private static function base64Url(string $bytes): string {
		return rtrim(strtr(base64_encode($bytes), '+/', '-_'), '=');
	}

	private static function validValue(string $value, int $minimum, int $maximum): bool {
		$length = strlen($value);
		return $length >= $minimum && $length <= $maximum && preg_match('/^[A-Za-z0-9_-]+$/D', $value) === 1;
	}
}
