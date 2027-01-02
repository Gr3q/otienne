<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/support.php';

final class FreshRSS_Context {
	public static string $authType = 'http_auth';

	public static function systemConf(): object {
		return (object) ['auth_type' => self::$authType];
	}
}

require_once dirname(__DIR__, 2) . '/xExtension-ClientAuth/autoload.php';

$dataPath = sys_get_temp_dir() . '/calmcolumn-client-auth-' . bin2hex(random_bytes(8));
if (!mkdir($dataPath, 0700, true)) {
	throw new RuntimeException('Could not create temp data directory');
}
if (!defined('DATA_PATH')) {
	define('DATA_PATH', $dataPath);
}
register_shutdown_function(static function () use ($dataPath): void {
	removeDirectory($dataPath);
});
