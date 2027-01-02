<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class ApiError extends \RuntimeException {
	/** @param array<string, string> $headers */
	public function __construct(
		public readonly int $status,
		public readonly string $errorCode,
		public readonly array $headers = [],
	) {
		parent::__construct($errorCode);
	}
}
