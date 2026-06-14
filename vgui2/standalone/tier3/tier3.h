//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone tier3 compatibility header.
//          Thanatos VGUI2 uses accessor functions in Controls.h
//          instead of tier3 globals. This header exists for
//          any code that might include it.
//
// $NoKeywords: $
//=============================================================================//

#ifndef TIER3_H
#define TIER3_H

#include "tier1/interface.h"
#include "appframework/IAppSystem.h"

// Thanatos VGUI2 uses vgui2::surface(), vgui2::ivgui() etc.
// from Controls.h instead of tier3 globals

template< class IInterface >
class CTier3AppSystem : public CBaseAppSystem< IInterface >
{
};

#endif // TIER3_H
