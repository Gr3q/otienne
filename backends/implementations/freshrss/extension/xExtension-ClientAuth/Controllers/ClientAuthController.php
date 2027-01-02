<?php
declare(strict_types=1);

final class FreshExtension_ClientAuth_Controller extends FreshRSS_ActionController {
	public function __construct() {
		parent::__construct(\FreshRssClientAuth\AuthorizeView::class);
	}

	public function authorizeAction(): void {
		$requestMethod = is_string($_SERVER['REQUEST_METHOD'] ?? null) ? strtoupper($_SERVER['REQUEST_METHOD']) : '';
		if ($requestMethod !== 'GET' && $requestMethod !== 'POST') {
			$this->plainError(405, 'Method Not Allowed!', ['Allow' => 'GET, POST']);
			return;
		}
		if (!FreshRSS_Auth::hasAccess()) {
			Minz_Request::forward([
				'c' => 'auth',
				'a' => 'login',
				'params' => [
					'original_request' => Minz_Url::serialize(Minz_Request::modifiedCurrentRequest()),
				],
			]);
			return;
		}
		if ($requestMethod === 'POST' && !FreshRSS_Auth::isCsrfOk()) {
			$this->plainError(403, 'Bad Request!');
			return;
		}

		$clientId = Minz_Request::paramString('client_id', plaintext: true);
		$redirectUri = Minz_Request::paramString('redirect_uri', plaintext: true);
		$state = Minz_Request::paramString('state', plaintext: true);
		$challenge = Minz_Request::paramString('code_challenge', plaintext: true);
		$method = Minz_Request::paramString('code_challenge_method', plaintext: true);
		$responseType = Minz_Request::paramString('response_type', plaintext: true);

		$redirectAllowed = false;
		try {
			$redirectAllowed = \FreshRssClientAuth\Config::redirectAllowed($clientId, $redirectUri);
		} catch (\Throwable) {
			$redirectAllowed = false;
		}
		if (!$redirectAllowed) {
			$this->plainError(400, 'Bad Request!');
			return;
		}
		if ($responseType !== 'code'
			|| $method !== 'S256'
			|| preg_match('/^[A-Za-z0-9_-]{16,128}$/D', $state) !== 1
			|| preg_match('/^[A-Za-z0-9_-]{43}$/D', $challenge) !== 1) {
			$this->redirectError($redirectUri, $state, 'invalid_request');
			return;
		}

		$username = Minz_User::name();
		if (!is_string($username) || $username === '') {
			$this->plainError(403, 'Forbidden!');
			return;
		}
		try {
			$client = \FreshRssClientAuth\Config::requireClient($clientId);
		} catch (\Throwable) {
			$this->plainError(400, 'Bad Request!');
			return;
		}

		if ($requestMethod === 'POST') {
			$decision = Minz_Request::paramString('decision', plaintext: true);
			if ($decision === 'deny') {
				$this->redirectError($redirectUri, $state, 'access_denied');
				return;
			}
			if ($decision !== 'approve') {
				$this->plainError(400, 'Bad Request!');
				return;
			}
			try {
				$code = \FreshRssClientAuth\Store::createCode($username, $clientId, $challenge, $redirectUri);
			} catch (\Throwable) {
				$this->plainError(500, 'Internal Server Error!');
				return;
			}
			$this->redirect($redirectUri, http_build_query(['code' => $code, 'state' => $state], '', '&', PHP_QUERY_RFC3986));
			return;
		}

		header('Cache-Control: no-store');
		Minz_View::addBasePathname(dirname(__DIR__));
		$this->view->client_name = $client['name'];
		$this->view->username = $username;
		$this->view->authorize_params = [
			'_csrf' => FreshRSS_Auth::csrfToken(),
			'response_type' => $responseType,
			'client_id' => $clientId,
			'redirect_uri' => $redirectUri,
			'state' => $state,
			'code_challenge' => $challenge,
			'code_challenge_method' => $method,
		];
	}

	private function redirectError(string $redirectUri, string $state, string $error): void {
		$params = ['error' => $error];
		if ($state !== '') {
			$params['state'] = $state;
		}
		$this->redirect($redirectUri, http_build_query($params, '', '&', PHP_QUERY_RFC3986));
	}

	private function redirect(string $redirectUri, string $query): void {
		if (!str_contains($redirectUri, '?')) {
			$separator = '?';
		} elseif (str_ends_with($redirectUri, '?') || str_ends_with($redirectUri, '&')) {
			$separator = '';
		} else {
			$separator = '&';
		}
		header('Cache-Control: no-store');
		header('Location: ' . $redirectUri . $separator . $query, true, 302);
		exit;
	}

	/** @param array<string, string> $headers */
	private function plainError(int $status, string $message, array $headers = []): void {
		http_response_code($status);
		header('Content-Type: text/plain; charset=UTF-8');
		header('Cache-Control: no-store');
		foreach ($headers as $name => $value) {
			header($name . ': ' . $value);
		}
		echo $message;
		exit;
	}
}
