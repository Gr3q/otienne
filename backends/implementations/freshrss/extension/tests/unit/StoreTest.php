<?php
declare(strict_types=1);

require_once __DIR__ . '/bootstrap.php';

use FreshRssClientAuth\Store;

$issued = Store::issueToken('alice', TEST_CLIENT_ID);
check($issued['token'] !== '' && $issued['refreshToken'] !== '', 'issued token pair');
check((Store::findToken($issued['token'])['username'] ?? null) === 'alice', 'access token lookup');

$rotated = Store::rotateRefresh($issued['refreshToken'], TEST_CLIENT_ID);
check(is_array($rotated), 'refresh rotation');
check(Store::findToken($issued['token']) === null, 'old access revoked on rotation');
check(Store::rotateRefresh($issued['refreshToken'], TEST_CLIENT_ID) === null, 'old refresh single-use');
check((Store::findToken($rotated['token'])['username'] ?? null) === 'alice', 'rotated access valid');

Store::deleteToken($rotated['token']);
check(Store::findToken($rotated['token']) === null, 'revoked access invalid');
check(Store::rotateRefresh($rotated['refreshToken'], TEST_CLIENT_ID) === null, 'revoked refresh invalid');

$verifier = str_repeat('a', 43);
$code = Store::createCode('alice', TEST_CLIENT_ID, Store::challenge($verifier), TEST_REDIRECT_URI);
check(Store::consumeCode($code, $verifier, TEST_CLIENT_ID, TEST_REDIRECT_URI) !== null, 'code exchange');
check(Store::consumeCode($code, $verifier, TEST_CLIENT_ID, TEST_REDIRECT_URI) === null, 'code single-use');
