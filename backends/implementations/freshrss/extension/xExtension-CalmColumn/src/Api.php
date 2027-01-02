<?php
declare(strict_types=1);

namespace CalmColumnFreshRssBackend;

final class Api {
	public static function handle(): void {
		header('Content-Type: application/json; charset=UTF-8');
		header('Cache-Control: no-store');
		header('X-Content-Type-Options: nosniff');
		$action = is_string($_GET['action'] ?? null) ? $_GET['action'] : '';
		if ($action === 'metadata') {
			http_response_code(200);
			echo json_encode([
				'protocol' => 1,
				'extension_version' => '0.1.0',
				'implemented' => false,
				'capabilities' => [],
			], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
			return;
		}
		http_response_code(501);
		echo json_encode(['error' => 'not_implemented'], JSON_THROW_ON_ERROR);
	}
}
