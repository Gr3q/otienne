<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class Http {
	private const MAX_RESPONSE_BYTES = 1_048_576;

	public static function request(string $method, string $url, array $headers = [], ?string $body = null): array {
		if (!Config::validHttpUrl($url)) {
			throw new ApiError(502, 'network_failure');
		}
		$curl = curl_init($url);
		if ($curl === false) {
			throw new ApiError(500, 'internal');
		}

		$response = '';
		$options = [
			CURLOPT_CUSTOMREQUEST => $method,
			CURLOPT_HTTPHEADER => $headers,
			CURLOPT_TIMEOUT => 15,
			CURLOPT_CONNECTTIMEOUT => 5,
			CURLOPT_FOLLOWLOCATION => false,
			CURLOPT_SSL_VERIFYPEER => true,
			CURLOPT_SSL_VERIFYHOST => 2,
			CURLOPT_USERAGENT => 'FreshRSS-ClientAuth-Extension/1',
			CURLOPT_WRITEFUNCTION => static function ($handle, string $chunk) use (&$response): int {
				if (strlen($response) + strlen($chunk) > self::MAX_RESPONSE_BYTES) {
					return 0;
				}
				$response .= $chunk;
				return strlen($chunk);
			},
		];
		if (defined('CURLPROTO_HTTP') && defined('CURLPROTO_HTTPS')) {
			$options[CURLOPT_PROTOCOLS] = CURLPROTO_HTTP | CURLPROTO_HTTPS;
		}
		if ($body !== null) {
			$options[CURLOPT_POSTFIELDS] = $body;
		}
		curl_setopt_array($curl, $options);
		$result = curl_exec($curl);
		$error = curl_errno($curl);
		$status = (int) curl_getinfo($curl, CURLINFO_RESPONSE_CODE);
		curl_close($curl);

		if ($result === false || $error !== 0) {
			throw new ApiError(502, 'network_failure');
		}

		return ['status' => $status, 'body' => $response];
	}

	public static function json(string $method, string $url, array $headers = [], ?string $body = null): array {
		$response = self::request($method, $url, $headers, $body);
		if ($response['status'] !== 200) {
			throw new ApiError(502, 'network_failure');
		}
		try {
			$decoded = json_decode($response['body'], true, 64, JSON_THROW_ON_ERROR);
		} catch (\Throwable) {
			throw new ApiError(502, 'network_failure');
		}
		if (!is_array($decoded)) {
			throw new ApiError(502, 'network_failure');
		}
		return $decoded;
	}
}
