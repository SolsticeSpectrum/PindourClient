//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone VCR mode interface.
//          In the Source Engine, this records and plays back
//          input for deterministic replay.
//          Standalone: Not needed. Passthrough macros.
//
// $NoKeywords: $
//=============================================================================//

#ifndef VCRMODE_H
#define VCRMODE_H

// Standalone: VCR mode is not used
// These macros wrap standard functions so code compiles unchanged
#define VCRGenericString( operation, pEventName, pString ) pString
#define VCRHook_Time() time( NULL )

#endif // VCRMODE_H
