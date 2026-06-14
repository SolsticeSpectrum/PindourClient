#ifndef VPROF_TELEMETRY_H
#define VPROF_TELEMETRY_H
// Standalone: No telemetry
#define TelemetryTick()
#define TelemetrySetLockName( ... )
#define tmZone( ... )
#endif

#ifndef TELEMETRY_LEVEL0
#define TELEMETRY_LEVEL0 0
#endif
#ifndef TM_ZONE_DEFAULT
#define TM_ZONE_DEFAULT( ... )
#endif
#ifndef TM_ZONE_DEFAULT_PARAM
#define TM_ZONE_DEFAULT_PARAM( ... )
#endif
