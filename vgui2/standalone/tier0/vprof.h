//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone profiling macros.
//          Real-time hierarchical profile system.
//
//          Standalone build: All macros expand to nothing.
//          Profiling is an engine feature, not needed for UI.
//
// $NoKeywords: $
//=============================================================================//

#ifndef VPROF_H
#define VPROF_H

// All profiling macros are no-ops in standalone build
#define VPROF( name )
#define VPROF_( name, detail, group, bAssertAccounted, budgetFlags )
#define VPROF_BUDGET( name, group )
#define VPROF_BUDGET_FLAGS( name, group, flags )
#define VPROF_SCOPE_BEGIN( tag )
#define VPROF_SCOPE_END()
#define VPROF_ONLY( expression )
#define VPROF_INCREMENT_COUNTER( name, amount )
#define VPROF_INCREMENT_GROUP_COUNTER( name, group, amount )
#define VPROF_TEST_SPIKE( msec )
#define VPROF_ENTER_SCOPE( name )
#define VPROF_EXIT_SCOPE()

// Budget group names used by VGUI2 - define so code compiles
#define VPROF_BUDGETGROUP_VGUI		"VGUI"
#define VPROF_BUDGETGROUP_OTHER_VGUI	"Other VGUI"

#endif // VPROF_H
