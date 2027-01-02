<?php
declare(strict_types=1);

require_once __DIR__ . '/bootstrap.php';

use FreshRssClientAuth\ApiError;
use FreshRssClientAuth\Config;

putenv('CLIENT_AUTH_CLIENTS=' . TEST_CLIENT_AUTH_CLIENTS);

check(Config::PROTOCOL === 3, 'protocol version');
$metadata = json_decode(
	(string) file_get_contents(dirname(__DIR__, 2) . '/xExtension-ClientAuth/metadata.json'),
	true,
	16,
	JSON_THROW_ON_ERROR,
);
check(
	is_array($metadata) && Config::extensionVersion() === ($metadata['version'] ?? null),
	'extension version comes from metadata.json',
);
$clients = Config::clients();
check(isset($clients[TEST_CLIENT_ID]) && $clients[TEST_CLIENT_ID]['name'] === 'CalmColumn', 'client name');
check(Config::redirectAllowed(TEST_CLIENT_ID, TEST_REDIRECT_URI), 'allowed redirect');
check(!Config::redirectAllowed(TEST_CLIENT_ID, 'calmcolumn://auth/callback'), 'rejected old redirect');
check(Config::validRedirectUri('https://example.test/callback'), 'valid https redirect');
check(!Config::validRedirectUri('https://example.test/callback#fragment'), 'fragment rejected');
check(Config::validHttpUrl('https://idp.example/metadata'), 'valid https OIDC URL');
check(Config::validHttpUrl('http://127.0.0.1:8080/metadata'), 'loopback IPv4 HTTP OIDC URL');
check(Config::validHttpUrl('http://localhost:8080/metadata'), 'localhost HTTP OIDC URL');
check(Config::validHttpUrl('http://[::1]:8080/metadata'), 'loopback IPv6 HTTP OIDC URL');
check(!Config::validHttpUrl('http://idp.example/metadata'), 'non-loopback HTTP OIDC URL rejected');
check(!Config::validHttpUrl('http://192.168.1.10/metadata'), 'LAN HTTP OIDC URL rejected');
try {
	Config::requireClient('unknown');
	check(false, 'unknown client should fail');
} catch (ApiError $error) {
	check($error->status === 400 && $error->errorCode === 'invalid_client', 'unknown client status');
}

putenv('CLIENT_AUTH_CLIENTS={bad');
try {
	Config::clients();
	check(false, 'invalid clients config should fail');
} catch (ApiError $error) {
	check($error->status === 500, 'invalid clients config status');
} finally {
	putenv('CLIENT_AUTH_CLIENTS');
}
