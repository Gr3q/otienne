<?php
declare(strict_types=1);

namespace Otium\FreshrssAuth;

final class ApiError extends \RuntimeException {
	public function __construct(
		public readonly int $status,
		public readonly string $errorCode,
	) {
		parent::__construct($errorCode);
	}
}
