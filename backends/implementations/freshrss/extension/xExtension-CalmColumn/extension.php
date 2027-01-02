<?php
declare(strict_types=1);

final class CalmColumnExtension extends Minz_Extension {
	#[\Override]
	public function init(): void {
		parent::init();

		require_once __DIR__ . '/autoload.php';
		$this->registerHook(Minz_HookType::ApiMisc, $this->handleApi(...));
	}

	public function handleApi(): void {
		\CalmColumnFreshRssBackend\Api::handle();
	}
}
