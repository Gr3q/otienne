type LocalNetworkPermissionStatus = 'granted' | 'requestable' | 'blocked' | 'notRequired';

interface LocalNetworkPlatform {
  getStatus: () => Promise<LocalNetworkPermissionStatus>;
  requestPermission: () => Promise<LocalNetworkPermissionStatus>;
  openSettings: () => Promise<void>;
}

export type { LocalNetworkPermissionStatus, LocalNetworkPlatform };
