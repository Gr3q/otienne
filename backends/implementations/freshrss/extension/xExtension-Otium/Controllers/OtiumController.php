<?php
declare(strict_types=1);

final class FreshExtension_Otium_Controller extends Minz_ActionController {
	public function authorizeAction(): void {
		if (!FreshRSS_Auth::hasAccess()) {
			Minz_Request::forward(['c' => 'auth', 'a' => 'login']);
			return;
		}
		$redirectUri = Minz_Request::paramString('redirect_uri', plaintext: true);
		$state = Minz_Request::paramString('state', plaintext: true);
		$challenge = Minz_Request::paramString('code_challenge', plaintext: true);
		$method = Minz_Request::paramString('code_challenge_method', plaintext: true);
		if ($redirectUri !== \Otium\FreshrssAuth\Config::REDIRECT_URI
			|| $method !== 'S256'
			|| preg_match('/^[A-Za-z0-9_-]{16,128}$/D', $state) !== 1
			|| preg_match('/^[A-Za-z0-9_-]{43}$/D', $challenge) !== 1) {
			http_response_code(400);
			header('Content-Type: text/plain; charset=UTF-8');
			header('Cache-Control: no-store');
			echo 'Bad Request!';
			return;
		}
		$username = Minz_User::name();
		if (!is_string($username) || $username === '') {
			http_response_code(403);
			header('Content-Type: text/plain; charset=UTF-8');
			header('Cache-Control: no-store');
			echo 'Forbidden!';
			return;
		}
		$code = \Otium\FreshrssAuth\Store::createCode($username, $challenge, $redirectUri);
		$query = http_build_query(['code' => $code, 'state' => $state], '', '&', PHP_QUERY_RFC3986);
		header('Cache-Control: no-store');
		header('Location: ' . $redirectUri . '?' . $query, true, 302);
	}
}
