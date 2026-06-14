//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone math library.
//          Minimal subset needed by VGUI2.
//
//===========================================================================//

#ifndef MATH_LIB_H
#define MATH_LIB_H

#include <math.h>
#include "tier0/basetypes.h"

//-----------------------------------------------------------------------------
// AlignValue - Aligns a value to the next boundary of the given alignment
//-----------------------------------------------------------------------------
template< class T >
inline T AlignValue( T val, uintp alignment )
{
	return (T)( ( (uintp)val + alignment - 1 ) & ~( alignment - 1 ) );
}

//-----------------------------------------------------------------------------
// SimpleSpline - used by some animation code
//-----------------------------------------------------------------------------
inline float SimpleSpline( float value )
{
	float valueSquared = value * value;
	return ( 3 * valueSquared - 2 * valueSquared * value );
}

//-----------------------------------------------------------------------------
// SmallestPowerOfTwoGreaterOrEqual - used by utlblockmemory
//-----------------------------------------------------------------------------
inline uint32 SmallestPowerOfTwoGreaterOrEqual( uint32 x )
{
	x--;
	x |= x >> 1;
	x |= x >> 2;
	x |= x >> 4;
	x |= x >> 8;
	x |= x >> 16;
	x++;
	return x;
}

inline uint32 LargestPowerOfTwoLessThanOrEqual( uint32 x )
{
	if ( x == 0 ) return 0;
	x |= x >> 1;
	x |= x >> 2;
	x |= x >> 4;
	x |= x >> 8;
	x |= x >> 16;
	return x - ( x >> 1 );
}

//-----------------------------------------------------------------------------
// Remap a value in the range [A,B] to [C,D]
//-----------------------------------------------------------------------------
inline float RemapVal( float val, float A, float B, float C, float D)
{
	if ( A == B )
		return val >= B ? D : C;
	return C + (D - C) * (val - A) / (B - A);
}

inline float RemapValClamped( float val, float A, float B, float C, float D)
{
	if ( A == B )
		return val >= B ? D : C;
	float cVal = (val - A) / (B - A);
	cVal = clamp( cVal, 0.0f, 1.0f );
	return C + (D - C) * cVal;
}

#endif // MATH_LIB_H
