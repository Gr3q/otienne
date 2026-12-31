<?php
declare(strict_types=1);

namespace OtiumFreshRssBackend;

final class Problem extends \RuntimeException {
	private const DEFINITIONS = [
		'sessionExpired' => [401, 'session-expired', 'Session expired'],
		'unauthorized' => [403, 'unauthorized', 'Unauthorized'],
		'validationFailed' => [400, 'validation-failed', 'Validation failed'],
		'notFound' => [404, 'not-found', 'Not found'],
		'unsupported' => [405, 'unsupported', 'Unsupported'],
		'unavailable' => [503, 'unavailable', 'Service unavailable'],
		'rateLimited' => [429, 'rate-limited', 'Rate limited'],
		'internal' => [500, 'internal', 'Internal server error'],
	];

	public readonly int $status;
	public readonly string $type;
	public readonly string $title;
	public readonly string $problemCode;

	public function __construct(string $problemCode) {
		$this->problemCode = isset(self::DEFINITIONS[$problemCode]) ? $problemCode : 'internal';
		[$this->status, $slug, $this->title] = self::DEFINITIONS[$this->problemCode];
		$this->type = 'urn:otium:problem:' . $slug;
		parent::__construct($this->problemCode);
	}

	public function payload(): array {
		return [
			'type' => $this->type,
			'title' => $this->title,
			'status' => $this->status,
			'code' => $this->problemCode,
		];
	}
}
