<?php
declare(strict_types=1);

namespace OtiumFreshRssBackend;

final class Jobs {
	private const JOB_ID_PATTERN = '/^[0-9a-f]{32}$/D';
	private const STATUSES = ['running', 'completed', 'failed'];

	public static function create(string $username): string {
		$jobId = bin2hex(random_bytes(16));
		self::write($jobId, [
			'jobId' => $jobId,
			'owner' => $username,
			'status' => 'completed',
			'failures' => [],
		]);
		return $jobId;
	}

	public static function find(string $username, string $jobId): array {
		if (preg_match(self::JOB_ID_PATTERN, $jobId) !== 1) {
			throw new Problem('notFound');
		}
		$directory = self::path();
		if (!is_dir($directory)) {
			throw new Problem('notFound');
		}
		$file = $directory . '/' . $jobId . '.json';
		if (!is_file($file)) {
			throw new Problem('notFound');
		}
		$raw = @file_get_contents($file);
		if (!is_string($raw) || $raw === '') {
			throw new Problem('notFound');
		}
		$record = json_decode($raw, true);
		if (!is_array($record)
			|| ($record['jobId'] ?? null) !== $jobId
			|| ($record['owner'] ?? null) !== $username) {
			throw new Problem('notFound');
		}
		$status = $record['status'] ?? null;
		$failures = $record['failures'] ?? null;
		if (!is_string($status) || !in_array($status, self::STATUSES, true) || !is_array($failures)) {
			throw new Problem('notFound');
		}
		return [
			'jobId' => $jobId,
			'status' => $status,
			'failures' => array_values($failures),
		];
	}

	private static function path(): string {
		return DATA_PATH . '/extensions-data/Otium/jobs';
	}

	private static function write(string $jobId, array $record): void {
		$directory = self::path();
		if (!is_dir($directory)) {
			@mkdir($directory, 0700, true);
		}
		if (!is_dir($directory) || !is_writable($directory)) {
			throw new Problem('internal');
		}
		$temp = tempnam($directory, '.tmp-');
		if ($temp === false) {
			throw new Problem('internal');
		}
		try {
			$json = json_encode($record, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
			if (file_put_contents($temp, $json, LOCK_EX) === false) {
				throw new Problem('internal');
			}
			@chmod($temp, 0600);
			if (!@rename($temp, $directory . '/' . $jobId . '.json')) {
				throw new Problem('internal');
			}
		} finally {
			if (is_file($temp)) {
				@unlink($temp);
			}
		}
	}
}
