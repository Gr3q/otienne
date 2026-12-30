type ServiceDataLocation = 'local' | 'mixed' | 'server';

interface BackendService {
  readonly id: string;
  readonly backendKind: string;
  readonly dataLocation: ServiceDataLocation;
  readonly labelKey: 'auth.services.freshrssGreader.label';
}

const freshrssGreaderService: BackendService = {
  backendKind: 'greader',
  dataLocation: 'mixed',
  id: 'freshrss-greader',
  labelKey: 'auth.services.freshrssGreader.label',
};

const services: readonly BackendService[] = [freshrssGreaderService];

const defaultService = freshrssGreaderService;

const serviceById = (serviceId: string): BackendService | undefined =>
  services.find((service) => service.id === serviceId);

const serviceLabelKey = (serviceId: string) =>
  serviceById(serviceId)?.labelKey ?? ('auth.connect.serviceValue' as const);

const DATA_LOCATION_HELP_KEYS = {
  local: 'auth.connect.dataLocation.local',
  mixed: 'auth.connect.dataLocation.mixed',
  server: 'auth.connect.dataLocation.server',
} as const satisfies Record<ServiceDataLocation, string>;

const dataLocationHelpKey = (location: ServiceDataLocation) => DATA_LOCATION_HELP_KEYS[location];

const CREDENTIAL_HELP_KEYS = [
  {
    fieldId: 'api_password',
    key: 'auth.services.freshrssGreader.apiPasswordHelp',
    serviceId: freshrssGreaderService.id,
  },
] as const;

const credentialHelpKey = (serviceId: string, fieldId: string) =>
  CREDENTIAL_HELP_KEYS.find((entry) => entry.serviceId === serviceId && entry.fieldId === fieldId)
    ?.key;

export { credentialHelpKey, dataLocationHelpKey, defaultService, serviceLabelKey, services };
export type { BackendService, ServiceDataLocation };
