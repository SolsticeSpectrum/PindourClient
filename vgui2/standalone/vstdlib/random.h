//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone random number generation.
//
// $NoKeywords: $
//=============================================================================//

#ifndef VSTDLIB_RANDOM_H
#define VSTDLIB_RANDOM_H

#include <stdlib.h>

inline int RandomInt( int nMin, int nMax )
{
	if ( nMin >= nMax ) return nMin;
	return nMin + ( rand() % ( nMax - nMin + 1 ) );
}

inline float RandomFloat( float flMin = 0.0f, float flMax = 1.0f )
{
	return flMin + ( (float)rand() / (float)RAND_MAX ) * ( flMax - flMin );
}

#endif // VSTDLIB_RANDOM_H
