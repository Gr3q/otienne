<?php
declare(strict_types=1);

final class FreshExtension_ClientAuth_Controller extends Minz_ActionController {
	public function authorizeAction(): void {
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
			$code = \FreshRssClientAuth\Store::createCode($username, $clientId, $challenge, $redirectUri);
		} catch (\Throwable) {
			$this->plainError(500, 'Internal Server Error!');
			return;
		}
		$this->redirect($redirectUri, http_build_query(['code' => $code, 'state' => $state], '', '&', PHP_QUERY_RFC3986));
	}

	private function redirectError(string $redirectUri, string $state, string $error): void {
		$params = ['error' => $error];
		if ($state !== '') {
			$params['state'] = $state;
		}
		$this->redirect($redirectUri, http_build_query($params, '', '&', PHP_QUERY_RFC3986));
	}

	private function redirect(string $redirectUri, string $query): void {
		$separator = str_contains($redirectUri, '?') ? '&' : '?';
		header('Cache-Control: no-store');
		header('Location: ' . $redirectUri . $separator . $query, true, 302);
	}

	private function plainError(int $status, string $message): void {
		http_response_code($status);
		header('Content-Type: text/plain; charset=UTF-8');
		header('Cache-Control: no-store');
		echo $message;
	}
}
