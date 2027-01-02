<?php
declare(strict_types=1);

namespace CalmColumnFreshRssBackend;

final class Storage {
	public static function root(): string {
		return self::ensureDirectory(DATA_PATH . '/extensions-data/CalmColumn');
	}

	public static function userDirectory(string $username): string {
		$users = self::ensureDirectory(self::root() . '/users');
		return self::ensureDirectory($users . '/' . hash('sha256', $username));
	}

	public static function subDirectory(string $username, string $name): string {
		return self::ensureDirectory(self::userDirectory($username) . '/' . $name);
	}

	public static function readJson(string $path): ?array {
		if (!is_file($path)) {
			return null;
		}
		$raw = @file_get_contents($path);
		if (!is_string($raw) || $raw === '') {
			return null;
		}
		$decoded = json_decode($raw, true);
		return is_array($decoded) ? $decoded : null;
	}

	public static function writeJson(string $path, array $value): void {
		$directory = dirname($path);
		if (!is_dir($directory) || !is_writable($directory)) {
			throw new Problem('internal');
		}
		$temp = tempnam($directory, '.tmp-');
		if ($temp === false) {
			throw new Problem('internal');
		}
		try {
			$json = json_encode($value, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
			if (file_put_contents($temp, $json, LOCK_EX) === false) {
				throw new Problem('internal');
			}
			@chmod($temp, 0600);
			if (!@rename($temp, $path)) {
				throw new Problem('internal');
			}
		} finally {
			if (is_file($temp)) {
				@unlink($temp);
			}
		}
	}

	public static function randomId(int $bytes = 24): string {
		return self::base64Url(random_bytes($bytes));
	}

	public static function validToken(string $value, int $minimum = 16, int $maximum = 128): bool {
		$length = strlen($value);
		return $length >= $minimum && $length <= $maximum && preg_match('/^[A-Za-z0-9_-]+$/D', $value) === 1;
	}

	public static function base64Url(string $bytes): string {
		return rtrim(strtr(base64_encode($bytes), '+/', '-_'), '=');
	}

	public static function prune(string $directory, string $pattern, int $maxAgeSeconds): void {
		$files = glob($directory . '/' . $pattern);
		if (!is_array($files)) {
			return;
		}
		$threshold = time() - $maxAgeSeconds;
		foreach ($files as $path) {
			if (is_file($path) && filemtime($path) < $threshold) {
				@unlink($path);
			}
		}
	}

	private static function ensureDirectory(string $directory): string {
		if (!is_dir($directory) && !@mkdir($directory, 0700, true) && !is_dir($directory)) {
			throw new Problem('internal');
		}
		if (!is_writable($directory)) {
			throw new Problem('internal');
		}
		return $directory;
	}
}
