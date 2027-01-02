import { literal } from 'zod';
import type { LocalNetworkPermissionStatus } from './local-network-platform';

const localNetworkPermissionStatusSchema = literal([
  'granted',
  'requestable',
  'blocked',
  'notRequired',
]);

const parseLocalNetworkPermissionStatus = (value: unknown): LocalNetworkPermissionStatus =>
  localNetworkPermissionStatusSchema.parse(value);

export { parseLocalNetworkPermissionStatus };
