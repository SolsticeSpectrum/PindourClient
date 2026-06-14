//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone base type definitions.
//          Self-contained replacement for Source Engine basetypes.h.
//
// $NoKeywords: $
//=============================================================================//

#ifndef BASETYPES_H
#define BASETYPES_H

#include "tier0/platform.h"
#include <stdint.h>
#include <float.h>
#include <limits.h>

//-----------------------------------------------------------------------------
// Type definitions
//-----------------------------------------------------------------------------
typedef unsigned char		byte;
typedef unsigned char		uint8;
typedef signed char			int8;

#if defined( _WIN32 )
	typedef __int16				int16;
	typedef unsigned __int16	uint16;
	typedef __int32				int32;
	typedef unsigned __int32	uint32;
	typedef __int64				int64;
	typedef unsigned __int64	uint64;
#else
	typedef short				int16;
	typedef unsigned short		uint16;
	typedef int					int32;
	typedef unsigned int		uint32;
	typedef long long			int64;
	typedef unsigned long long	uint64;
#endif

typedef unsigned int		uint;
typedef float				float32;
typedef double				float64;

// portability / 64-bit compatible pointer types
#ifdef PLATFORM_64BITS
typedef unsigned long long	uintp;
typedef long long			intp;
#else
typedef unsigned int		uintp;
typedef int					intp;
#endif

// boolean types used by Valve
typedef int					BOOL;
typedef int					qboolean;

// unsigned char shorthand
typedef unsigned char		uchar;

// Unicode character types
typedef uint32				uchar32;
typedef uint16				uchar16;
typedef uint16				ucs2;

// Linux-specific 64-bit types (lint64 = "long int 64")
// On 64-bit Linux, long is 64 bits (LP64 model)
#ifdef PLATFORM_64BITS
typedef long				lint64;
typedef unsigned long		ulint64;
#else
typedef long long			lint64;
typedef unsigned long long	ulint64;
#endif

//-----------------------------------------------------------------------------
// Valve convention for INVALID handles
//-----------------------------------------------------------------------------
// INVALID_INDEX is defined as a static const in UTL classes, not as a macro
// #define INVALID_INDEX -1

//-----------------------------------------------------------------------------
// Valve-style boolean constants
//-----------------------------------------------------------------------------
#ifndef TRUE
#define TRUE  1
#define FALSE 0
#endif

//-----------------------------------------------------------------------------
// null macro (Valve uses lowercase 'null' in some places)
//-----------------------------------------------------------------------------
#ifndef null
#define null 0
#endif

//-----------------------------------------------------------------------------
// Valve float helpers
//-----------------------------------------------------------------------------
#ifndef FLOAT32_NAN_BITS
#define FLOAT32_NAN_BITS     (uint32)0x7FC00000
#define FLOAT32_NAN          BitsToFloat( FLOAT32_NAN_BITS )
#endif

#ifndef FLT_MAX
#define FLT_MAX 3.402823466e+38F
#endif

inline float BitsToFloat( uint32 i )
{
	union { float f; uint32 u; } convert;
	convert.u = i;
	return convert.f;
}

inline uint32 FloatToBits( float f )
{
	union { float f; uint32 u; } convert;
	convert.f = f;
	return convert.u;
}

inline bool IsFloatNaN( float f )
{
	return ( FloatToBits(f) & 0x7F800000 ) == 0x7F800000;
}

//-----------------------------------------------------------------------------
// Vector-ish forward declarations used by some Valve headers
//-----------------------------------------------------------------------------
struct color32
{
	byte r, g, b, a;
};

//-----------------------------------------------------------------------------
// ALIGN helpers
//-----------------------------------------------------------------------------
#define IsPowerOfTwo( x )	( ((x) != 0) && !( ((x) & ((x) - 1)) != 0 ) )

//-----------------------------------------------------------------------------
// Macro for converting pointers to ints and back
//-----------------------------------------------------------------------------
#define INT_TO_POINTER( i ) (void *)( (intp)(i) )
#define POINTER_TO_INT( p ) (int)(intp)( (void *)(p) )

//-----------------------------------------------------------------------------
// UNREACHED macro
//-----------------------------------------------------------------------------
#define UNREACHED() Assert(0)

//-----------------------------------------------------------------------------
// Valve vec_t type
//-----------------------------------------------------------------------------
typedef float vec_t;

//-----------------------------------------------------------------------------
// Valve REFERENCE macros
//-----------------------------------------------------------------------------
template <class T>
inline T& IsUnused( T& x ) { NOTE_UNUSED( x ); return x; }

//-----------------------------------------------------------------------------
// Compile-time assert
//-----------------------------------------------------------------------------
#ifndef COMPILE_TIME_ASSERT
	#define COMPILE_TIME_ASSERT( pred )  static_assert( pred, #pred )
#endif

#endif // BASETYPES_H
