//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Common macros
//
// $NoKeywords: $
//=============================================================================//

#ifndef COMMONMACROS_H
#define COMMONMACROS_H

#include "tier0/platform.h"

// Macro for testing flags
// #define IsFlagSet( flags, bit )			( !!( (flags) & (bit) ) )
#define SetFlags( flags, bit )			( (flags) |= (bit) )
#define ClearFlags( flags, bit )		( (flags) &= ~(bit) )

// Swap values
#define SWAP( a, b, temp )  ( (temp) = (a), (a) = (b), (b) = (temp) )

#endif // COMMONMACROS_H
