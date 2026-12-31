<?php
declare(strict_types=1);

$extensionRoot = dirname(__DIR__);
$dataPath = sys_get_temp_dir() . '/otium-client-auth-' . bin2hex(random_bytes(8));
if (!mkdir($dataPath, 0700, true)) {
	fwrite(STDERR, "Could not create temp data directory\n");
	exit(1);
}
define('DATA_PATH', $dataPath);
putenv('CLIENT_AUTH_CLIENTS=' . json_encode([
	'otium' => [
		'name' => 'Otium',
		'redirectUris' => ['dev.otium.reader://auth/callback'],
	],
], JSON_THROW_ON_ERROR));
require $extensionRoot . '/xExtension-ClientAuth/autoload.php';

use FreshRssClientAuth\ApiError;
use FreshRssClientAuth\Config;
use FreshRssClientAuth\Store;

function check(bool $condition, string $message): void {
	if (!$condition) {
		fwrite(STDERR, "Failed: {$message}\n");
		exit(1);
	}
}

$clients = Config::clients();
check(isset($clients['otium']) && $clients['otium']['name'] === 'Otium', 'client name');
check(Config::redirectAllowed('otium', 'dev.otium.reader://auth/callback'), 'allowed redirect');
check(!Config::redirectAllowed('otium', 'otium://auth/callback'), 'rejected old redirect');
check(Config::validRedirectUri('https://example.test/callback'), 'valid https redirect');
check(!Config::validRedirectUri('https://example.test/callback#fragment'), 'fragment rejected');

$issued = Store::issueToken('alice', 'otium');
check($issued['token'] !== '' && $issued['refreshToken'] !== '', 'issued token pair');
check((Store::findToken($issued['token'])['username'] ?? null) === 'alice', 'access token lookup');

$rotated = Store::rotateRefresh($issued['refreshToken'], 'otium');
check(is_array($rotated), 'refresh rotation');
check(Store::findToken($issued['token']) === null, 'old access revoked on rotation');
check(Store::rotateRefresh($issued['refreshToken'], 'otium') === null, 'old refresh single-use');
check((Store::findToken($rotated['token'])['username'] ?? null) === 'alice', 'rotated access valid');

Store::deleteToken($rotated['token']);
check(Store::findToken($rotated['token']) === null, 'revoked access invalid');
check(Store::rotateRefresh($rotated['refreshToken'], 'otium') === null, 'revoked refresh invalid');

$verifier = str_repeat('a', 43);
$code = Store::createCode('alice', 'otium', Store::challenge($verifier), 'dev.otium.reader://auth/callback');
check(Store::consumeCode($code, $verifier, 'otium', 'dev.otium.reader://auth/callback') !== null, 'code exchange');
check(Store::consumeCode($code, $verifier, 'otium', 'dev.otium.reader://auth/callback') === null, 'code single-use');

putenv('CLIENT_AUTH_CLIENTS={bad');
try {
	Config::clients();
	check(false, 'invalid clients config should fail');
} catch (ApiError $error) {
	check($error->status === 500, 'invalid clients config status');
}
putenv('CLIENT_AUTH_CLIENTS');

$iterator = new RecursiveIteratorIterator(
	new RecursiveDirectoryIterator($dataPath, FilesystemIterator::SKIP_DOTS),
	RecursiveIteratorIterator::CHILD_FIRST,
);
foreach ($iterator as $item) {
	if ($item->isDir()) {
		rmdir($item->getPathname());
	} else {
		unlink($item->getPathname());
	}
}
rmdir($dataPath);
