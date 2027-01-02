<?php
declare(strict_types=1);

namespace CalmColumnFreshRssBackend;

final class Ids {
	public static function sourceId(string $username, int|string $sourceId): string {
		return 'src_' . substr(hash('sha256', 'source:' . $username . "\0" . $sourceId), 0, 32);
	}

	public static function articleId(string $username, string $articleId): string {
		return 'art_' . substr(hash('sha256', 'article:' . $username . "\0" . $articleId), 0, 32);
	}

	public static function encodeCursor(string $entryId, int $date, string $context): string {
		return self::seal(['kind' => 'articles', 'id' => $entryId, 'date' => $date, 'context' => $context]);
	}

	/** @return array{0:string,1:int} */
	public static function decodeCursor(string $cursor, string $context): array {
		$payload = self::unseal($cursor);
		$entryId = $payload['id'] ?? null;
		$date = $payload['date'] ?? null;
		$storedContext = $payload['context'] ?? null;
		if (($payload['kind'] ?? null) !== 'articles'
			|| !is_string($entryId)
			|| preg_match('/^[0-9]{1,20}$/D', $entryId) !== 1
			|| !is_int($date)
			|| !is_string($storedContext)
			|| !hash_equals($storedContext, $context)) {
			throw new Problem('validationFailed');
		}
		return [$entryId, $date];
	}

	public static function encodeSubscriptionCursor(string $title, string $sourceId): string {
		return self::seal(['kind' => 'subscriptions', 'title' => $title, 'sourceId' => $sourceId]);
	}

	/** @return array{title:string,sourceId:string} */
	public static function decodeSubscriptionCursor(string $cursor): array {
		$payload = self::unseal($cursor);
		$title = $payload['title'] ?? null;
		$sourceId = $payload['sourceId'] ?? null;
		if (($payload['kind'] ?? null) !== 'subscriptions'
			|| !is_string($title)
			|| !is_string($sourceId)
			|| preg_match('/^src_[0-9a-f]{32}$/D', $sourceId) !== 1) {
			throw new Problem('validationFailed');
		}
		return ['title' => $title, 'sourceId' => $sourceId];
	}

	public static function compareIds(string $left, string $right): int {
		$left = ltrim($left, '0');
		$right = ltrim($right, '0');
		$left = $left === '' ? '0' : $left;
		$right = $right === '' ? '0' : $right;
		$length = strlen($left) <=> strlen($right);
		return $length !== 0 ? $length : strcmp($left, $right);
	}

	public static function seal(array $payload): string {
		$key = self::key();
		$plain = json_encode($payload, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
		$nonce = substr(hash_hmac('sha256', $plain, $key, true), 0, 12);
		$tag = '';
		$cipher = openssl_encrypt($plain, 'aes-256-gcm', $key, OPENSSL_RAW_DATA, $nonce, $tag);
		if (!is_string($cipher) || strlen($tag) !== 16) {
			throw new Problem('internal');
		}
		return Storage::base64Url($nonce . $tag . $cipher);
	}

	public static function unseal(string $token): array {
		if ($token === '' || preg_match('/^[A-Za-z0-9_-]+$/D', $token) !== 1) {
			throw new Problem('validationFailed');
		}
		$padded = str_pad($token, (int) (ceil(strlen($token) / 4) * 4), '=', STR_PAD_RIGHT);
		$raw = base64_decode(strtr($padded, '-_', '+/'), true);
		if (!is_string($raw) || strlen($raw) < 29) {
			throw new Problem('validationFailed');
		}
		$nonce = substr($raw, 0, 12);
		$tag = substr($raw, 12, 16);
		$cipher = substr($raw, 28);
		$plain = openssl_decrypt($cipher, 'aes-256-gcm', self::key(), OPENSSL_RAW_DATA, $nonce, $tag);
		if (!is_string($plain)) {
			throw new Problem('validationFailed');
		}
		try {
			$decoded = json_decode($plain, true, 32, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new Problem('validationFailed');
		}
		if (!is_array($decoded)) {
			throw new Problem('validationFailed');
		}
		return $decoded;
	}

	private static function key(): string {
		$path = Storage::root() . '/cursor.key';
		if (!is_file($path)) {
			$handle = @fopen($path, 'x');
			if (is_resource($handle)) {
				$bytes = random_bytes(32);
				fwrite($handle, $bytes);
				fclose($handle);
				@chmod($path, 0600);
			} elseif (!is_file($path)) {
				throw new Problem('internal');
			}
		}
		$key = @file_get_contents($path);
		if (!is_string($key) || strlen($key) !== 32) {
			throw new Problem('internal');
		}
		return $key;
	}
}
