<?php
declare(strict_types=1);

namespace OtiumFreshRssBackend;

final class Ids {
	public static function sourceId(int|string $sourceId): string {
		return 'src_' . substr(hash('sha256', 'source:' . $sourceId), 0, 32);
	}

	public static function articleId(string $articleId): string {
		return 'art_' . substr(hash('sha256', 'article:' . $articleId), 0, 32);
	}

	public static function encodeCursor(string $entryId, int $date): string {
		return rtrim(strtr(base64_encode($entryId . ':' . $date), '+/', '-_'), '=');
	}

	/** @return array{0:string,1:int} */
	public static function decodeCursor(string $cursor): array {
		if ($cursor === '' || preg_match('/^[A-Za-z0-9_-]+$/D', $cursor) !== 1) {
			throw new Problem('validationFailed');
		}
		$padded = str_pad($cursor, (int) (ceil(strlen($cursor) / 4) * 4), '=', STR_PAD_RIGHT);
		$decoded = base64_decode(strtr($padded, '-_', '+/'), true);
		if (!is_string($decoded) || preg_match('/^([1-9][0-9]{0,18}):(0|[1-9][0-9]{0,10})$/D', $decoded, $matches) !== 1) {
			throw new Problem('validationFailed');
		}
		$date = (int) $matches[2];
		if (self::encodeCursor($matches[1], $date) !== $cursor) {
			throw new Problem('validationFailed');
		}
		return [$matches[1], $date];
	}
}
