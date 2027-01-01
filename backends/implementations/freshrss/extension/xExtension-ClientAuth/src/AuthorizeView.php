<?php
declare(strict_types=1);

namespace FreshRssClientAuth;

final class AuthorizeView extends \FreshRSS_View {
	public string $client_name = '';
	public string $username = '';
	/** @var array<string, string> */
	public array $authorize_params = [];
}
