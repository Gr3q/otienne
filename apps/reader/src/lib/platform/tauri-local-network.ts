import { invoke } from '@tauri-apps/api/core';
import type { LocalNetworkPlatform } from './local-network-platform';
import { parseLocalNetworkPermissionStatus } from './tauri-local-network-codec';

const createTauriLocalNetwork = (): LocalNetworkPlatform => ({
  getStatus: async () =>
    parseLocalNetworkPermissionStatus(await invoke<unknown>('local_network_get_status')),
  openSettings: async () => {
    await invoke('local_network_open_settings');
  },
  requestPermission: async () =>
    parseLocalNetworkPermissionStatus(await invoke<unknown>('local_network_request_permission')),
});

export { createTauriLocalNetwork };
