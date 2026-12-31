<?php
declare(strict_types=1);

spl_autoload_register(static function (string $class): void {
	$prefixes = [
		'Otium\\FreshrssAuth\\' => __DIR__ . '/src/',
		'Firebase\\JWT\\' => __DIR__ . '/vendor/firebase/php-jwt/',
	];

	foreach ($prefixes as $prefix => $baseDirectory) {
		if (!str_starts_with($class, $prefix)) {
			continue;
		}
		$relative = substr($class, strlen($prefix));
		$path = $baseDirectory . str_replace('\\', '/', $relative) . '.php';
		if (is_file($path)) {
			require_once $path;
		}
		return;
	}
});
