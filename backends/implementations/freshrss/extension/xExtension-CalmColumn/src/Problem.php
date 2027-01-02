<?php
declare(strict_types=1);

namespace CalmColumnFreshRssBackend;

final class Problem extends \RuntimeException {
	private const DEFINITIONS = [
		'sessionExpired' => [401, 'session-expired', 'Session expired', null],
		'unauthorized' => [403, 'unauthorized', 'Unauthorized', null],
		'validationFailed' => [400, 'validation-failed', 'Validation failed', null],
		'notFound' => [404, 'not-found', 'Not found', null],
		'unsupported' => [405, 'unsupported', 'Unsupported', null],
		'conflict' => [409, 'conflict', 'Conflict', null],
		'syncTokenExpired' => [409, 'sync-token-expired', 'Sync token expired', null],
		'unavailable' => [503, 'unavailable', 'Service unavailable', 10],
		'rateLimited' => [429, 'rate-limited', 'Rate limited', 5],
		'internal' => [500, 'internal', 'Internal server error', null],
	];

	public readonly int $status;
	public readonly string $type;
	public readonly string $title;
	public readonly string $problemCode;
	public readonly ?int $retryAfter;
	/** @var list<string>|null */
	public readonly ?array $fields;

	/** @param list<string>|null $fields */
	public function __construct(string $problemCode, ?int $retryAfter = null, ?array $fields = null) {
		$this->problemCode = isset(self::DEFINITIONS[$problemCode]) ? $problemCode : 'internal';
		[$this->status, $slug, $this->title, $defaultRetryAfter] = self::DEFINITIONS[$this->problemCode];
		$this->type = 'urn:calmcolumn:problem:' . $slug;
		$this->retryAfter = $retryAfter ?? $defaultRetryAfter;
		$this->fields = $fields;
		parent::__construct($this->problemCode);
	}

	public function payload(): array {
		$payload = [
			'type' => $this->type,
			'title' => $this->title,
			'status' => $this->status,
			'code' => $this->problemCode,
		];
		if ($this->retryAfter !== null) {
			$payload['retryAfter'] = $this->retryAfter;
		}
		if ($this->fields !== null) {
			$payload['fields'] = $this->fields;
		}
		return $payload;
	}
}
