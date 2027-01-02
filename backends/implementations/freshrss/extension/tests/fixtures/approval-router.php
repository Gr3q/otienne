<?php
declare(strict_types=1);

$dataPath = getenv('CALMCOLUMN_TEST_DATA_PATH');
if (!is_string($dataPath) || $dataPath === '') {
	http_response_code(500);
	exit;
}
define('DATA_PATH', $dataPath);

class Minz_View {
	public static function addBasePathname(string $path): void {}
}

class FreshRSS_View extends Minz_View {
	public string $rss_title = '';
	public string $html_url = '';
}

class Minz_ActionController {
	protected Minz_View $view;

	public function __construct(string $viewType = '') {
		$view = null;
		if ($viewType !== '' && class_exists($viewType)) {
			$candidate = new $viewType();
			if ($candidate instanceof Minz_View) {
				$view = $candidate;
			}
		}
		if ($view === null && class_exists(self::$defaultViewType)) {
			$candidate = new self::$defaultViewType();
			if ($candidate instanceof Minz_View) {
				$view = $candidate;
			}
		}
		$this->view = $view ?? new Minz_View();
	}

	public static string $defaultViewType = Minz_View::class;

	public function view(): Minz_View {
		return $this->view;
	}
}

class FreshRSS_ActionController extends Minz_ActionController {
	public function __construct(string $viewType = '') {
		parent::__construct($viewType === '' ? FreshRSS_View::class : $viewType);
	}
}

final class FreshRSS_Auth {
	private const CSRF = 'test-csrf-token';

	public static function hasAccess(): bool {
		$cookie = is_string($_SERVER['HTTP_COOKIE'] ?? null) ? $_SERVER['HTTP_COOKIE'] : '';
		return preg_match('/(?:^|;\s*)calmcolumn_test_auth=1(?:;|$)/', $cookie) === 1;
	}

	public static function csrfToken(): string {
		return self::CSRF;
	}

	public static function isCsrfOk(?string $token = null): bool {
		$token ??= is_string($_POST['_csrf'] ?? null) ? $_POST['_csrf'] : '';
		return $token !== '' && hash_equals(self::CSRF, $token);
	}
}

final class Minz_User {
	public static function name(): string {
		return 'alice';
	}
}

final class Minz_Request {
	public static function paramString(string $key, bool $plaintext = false): string {
		foreach ([$_POST[$key] ?? null, $_GET[$key] ?? null] as $value) {
			if (is_string($value)) {
				return $value;
			}
		}
		return '';
	}

	/** @return array{c:string,a:string,params:array<string,string>} */
	public static function modifiedCurrentRequest(): array {
		$params = [];
		foreach ($_GET as $key => $value) {
			if (is_string($key) && is_string($value)) {
				$params[$key] = $value;
			}
		}
		unset($params['c'], $params['a']);
		return ['c' => 'ClientAuth', 'a' => 'authorize', 'params' => $params];
	}

	/** @param array{c:string,a:string,params?:array<string,mixed>} $url */
	public static function forward(array $url): void {
		$query = http_build_query($url['params'] ?? [], '', '&', PHP_QUERY_RFC3986);
		$location = './?c=' . rawurlencode($url['c']) . '&a=' . rawurlencode($url['a'])
			. ($query === '' ? '' : '&' . $query);
		header('Location: ' . $location, true, 302);
	}
}

final class Minz_Url {
	/** @param array<string, mixed>|null $url */
	public static function serialize(?array $url = []): string {
		return base64_encode(json_encode($url ?? [], JSON_THROW_ON_ERROR));
	}

	/** @param array{c?:string,a?:string,params?:array<string,mixed>}|string $url */
	public static function display(string|array $url = [], string $encoding = 'html'): string {
		$controller = is_array($url) ? (string) ($url['c'] ?? 'index') : 'index';
		$action = is_array($url) ? (string) ($url['a'] ?? 'index') : 'index';
		$separator = $encoding === 'html' ? '&amp;' : '&';
		return './?c=' . rawurlencode($controller) . $separator . 'a=' . rawurlencode($action);
	}
}

final class FreshRSS_Context {}

$extensionRoot = dirname(__DIR__, 2);
require $extensionRoot . '/xExtension-ClientAuth/autoload.php';
require $extensionRoot . '/xExtension-ClientAuth/Controllers/ClientAuthController.php';

$controller = new FreshExtension_ClientAuth_Controller();
$controller->authorizeAction();

$view = $controller->view();
$method = is_string($_SERVER['REQUEST_METHOD'] ?? null) ? strtoupper($_SERVER['REQUEST_METHOD']) : '';

if ($method === 'GET' && FreshRSS_Auth::hasAccess() && $view->client_name !== '') {
	$template = $extensionRoot . '/xExtension-ClientAuth/views/ClientAuth/authorize.phtml';
	$renderer = Closure::bind(function () use ($template): void {
		include $template;
	}, $view, FreshRSS_View::class);
	if ($renderer !== null) {
		$renderer();
	}
}
