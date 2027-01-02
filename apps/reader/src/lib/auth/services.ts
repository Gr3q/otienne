type ServiceDataLocation = 'local' | 'mixed' | 'server';

type ServiceLabelKey =
  | 'auth.services.freshrssGreader.label'
  | 'auth.services.freshrssExtension.label'
  | 'auth.services.local.label';

interface BackendService {
  readonly id: string;
  readonly backendKind: string;
  readonly dataLocation: ServiceDataLocation;
  readonly labelKey: ServiceLabelKey;
}

const freshrssGreaderService: BackendService = {
  backendKind: 'greader',
  dataLocation: 'mixed',
  id: 'freshrss-greader',
  labelKey: 'auth.services.freshrssGreader.label',
};

const freshrssExtensionService: BackendService = {
  backendKind: 'freshrss',
  dataLocation: 'server',
  id: 'freshrss-extension',
  labelKey: 'auth.services.freshrssExtension.label',
};

const localService: BackendService = {
  backendKind: 'local',
  dataLocation: 'local',
  id: 'local',
  labelKey: 'auth.services.local.label',
};

const services: readonly BackendService[] = [
  freshrssGreaderService,
  freshrssExtensionService,
  localService,
];

const defaultService = freshrssGreaderService;

const serviceById = (serviceId: string): BackendService | undefined =>
  services.find((service) => service.id === serviceId);

const isServerService = (serviceId: string): boolean => serviceId !== localService.id;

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

export {
  credentialHelpKey,
  dataLocationHelpKey,
  defaultService,
  isServerService,
  serviceById,
  serviceLabelKey,
  services,
};

export type { BackendService, ServiceDataLocation, ServiceLabelKey };
