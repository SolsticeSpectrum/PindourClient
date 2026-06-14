//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone platform detection and base macros.
//          Self-contained replacement for Source Engine tier0/platform.h.
//          No external dependencies.
//
// $NoKeywords: $
//
//===========================================================================//

#ifndef PLATFORM_H
#define PLATFORM_H

#if defined(__x86_64__) || defined(_WIN64) || defined(__aarch64__)
#define PLATFORM_64BITS 1
#endif

#if defined(__GCC__) || defined(__GNUC__)
#define COMPILER_GCC 1
#endif

#ifdef __clang__
#define COMPILER_CLANG 1
#endif

#define __STDC_LIMIT_MACROS
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <new>

//-----------------------------------------------------------------------------
// Platform detection
//-----------------------------------------------------------------------------
#ifdef _WIN32
	#define IsLinux() false
	#define IsOSX() false
	#define IsPosix() false
	#define IsBSD() false
	#define IsWindows() true
	#define IsPC() true
	#define IsConsole() false
	#define IsX360() false
	#define IsPS3() false
	#define PLATFORM_WINDOWS 1
#elif defined(__linux__)
	#ifndef POSIX
	#define POSIX 1
	#endif
	#ifndef LINUX
	#define LINUX 1
	#endif
	#ifndef _LINUX
	#define _LINUX 1
	#endif
	#define PLATFORM_LINUX 1
	#define PLATFORM_POSIX 1
	#define IsLinux() true
	#define IsOSX() false
	#define IsPosix() true
	#define IsBSD() false
	#define IsWindows() false
	#define IsPC() true
	#define IsConsole() false
	#define IsX360() false
	#define IsPS3() false
#elif defined(__APPLE__)
	#ifndef POSIX
	#define POSIX 1
	#endif
	#define OSX 1
	#define PLATFORM_OSX 1
	#define PLATFORM_POSIX 1
	#define IsLinux() false
	#define IsOSX() true
	#define IsPosix() true
	#define IsBSD() false
	#define IsWindows() false
	#define IsPC() true
	#define IsConsole() false
	#define IsX360() false
	#define IsPS3() false
#endif

#define IsXbox() false

#ifdef _RETAIL
#define IsRetail() true
#else
#define IsRetail() false
#endif

#ifdef _DEBUG
	#define IsRelease() false
	#define IsDebug() true
#else
	#define IsRelease() true
	#define IsDebug() false
#endif

//-----------------------------------------------------------------------------
// DLL export/import macros
//-----------------------------------------------------------------------------
#ifdef _WIN32
	#define DLL_EXPORT   __declspec(dllexport)
	#define DLL_IMPORT   __declspec(dllimport)
	#define DLL_CLASS_EXPORT   __declspec(dllexport)
	#define DLL_CLASS_IMPORT   __declspec(dllimport)
	#define DLL_GLOBAL_EXPORT  __declspec(dllexport)
	#define DLL_GLOBAL_IMPORT  __declspec(dllimport)
#else
	#define DLL_EXPORT   __attribute__((visibility("default")))
	#define DLL_IMPORT
	#define DLL_CLASS_EXPORT   __attribute__((visibility("default")))
	#define DLL_CLASS_IMPORT
	#define DLL_GLOBAL_EXPORT  __attribute__((visibility("default")))
	#define DLL_GLOBAL_IMPORT
#endif

//-----------------------------------------------------------------------------
// Calling conventions
//-----------------------------------------------------------------------------
#ifdef _WIN32
	#define FASTCALL __fastcall
	#define FORCEINLINE __forceinline
#else
	#ifndef __cdecl
	#define __cdecl
	#endif
	#ifndef __stdcall
	#define __stdcall
	#endif
	#define FASTCALL
	#define FORCEINLINE inline __attribute__((always_inline))
#endif

//-----------------------------------------------------------------------------
// Interface macros - standalone, no DLL loading
//-----------------------------------------------------------------------------
#define PLATFORM_INTERFACE extern
#define PLATFORM_OVERLOAD
#define PLATFORM_CLASS

#ifndef abstract_class
#define abstract_class class
#endif

#ifndef NO_VTABLE
	#ifdef _MSC_VER
		#define NO_VTABLE __declspec(novtable)
	#else
		#define NO_VTABLE
	#endif
#endif

#ifndef NORETURN
	#ifdef _WIN32
		#define NORETURN __declspec(noreturn)
	#else
		#define NORETURN __attribute__((noreturn))
	#endif
#endif

#ifndef PRINTF_FORMAT_STRING
#define PRINTF_FORMAT_STRING
#endif

#ifndef FMTFUNCTION
	#if defined(COMPILER_GCC) || defined(COMPILER_CLANG)
		#define FMTFUNCTION( fmtargnumber, firstvarargnumber ) __attribute__((format( printf, fmtargnumber, firstvarargnumber )))
	#else
		#define FMTFUNCTION( fmtargnumber, firstvarargnumber )
	#endif
#endif

#ifndef ALIGN16
	#ifdef _WIN32
		#define ALIGN16 __declspec(align(16))
	#else
		#define ALIGN16 __attribute__((aligned(16)))
	#endif
#endif

#ifndef ALIGN4
#define ALIGN4
#endif

//-----------------------------------------------------------------------------
// Suppress unused variable warnings
//-----------------------------------------------------------------------------
#define NOTE_UNUSED( x )	(void)(x)

//-----------------------------------------------------------------------------
// Portable wchar_t / tchar
//-----------------------------------------------------------------------------
#ifndef _WIN32
	#ifndef tchar
	typedef char tchar;
	#endif
	#ifndef _T
	#define _T( x ) x
	#endif
	#ifndef __TFILE__
	#define __TFILE__ __FILE__
	#endif
#else
	typedef char tchar;
	#define _T( x ) x
	#define __TFILE__ __FILE__
#endif

// wchar_t helpers used throughout VGUI2
typedef wchar_t wchar;

//-----------------------------------------------------------------------------
// DebuggerBreak
//-----------------------------------------------------------------------------
#ifdef _WIN32
	#define DebuggerBreak()  __debugbreak()
#elif defined(POSIX)
	#if defined(__i386__) || defined(__x86_64__)
		#define DebuggerBreak()  __asm__ __volatile__("int3")
	#else
		#define DebuggerBreak()  raise(SIGTRAP)
	#endif
#endif

//-----------------------------------------------------------------------------
// ARRAYSIZE
//-----------------------------------------------------------------------------
#ifndef Q_ARRAYSIZE
#define Q_ARRAYSIZE ARRAYSIZE
#endif
#ifndef ARRAYSIZE
#define ARRAYSIZE( a ) ( sizeof(a) / sizeof((a)[0]) )
#endif

#ifndef V_ARRAYSIZE
#define V_ARRAYSIZE( a ) ARRAYSIZE( a )
#endif

//-----------------------------------------------------------------------------
// MAX_PATH
//-----------------------------------------------------------------------------
#ifndef MAX_PATH
#define MAX_PATH 260
#endif

#ifndef MAX_UNICODE_PATH
#define MAX_UNICODE_PATH 32767
#endif

//-----------------------------------------------------------------------------
// COMPILE_TIME_ASSERT
//-----------------------------------------------------------------------------
#ifdef _DEBUG
	#if !defined( PLAT_COMPILE_TIME_ASSERT )
	#define PLAT_COMPILE_TIME_ASSERT( pred )	switch(0){case 0:case pred:;}
	#endif
#else
	#if !defined( PLAT_COMPILE_TIME_ASSERT )
	#define PLAT_COMPILE_TIME_ASSERT( pred )
	#endif
#endif

//-----------------------------------------------------------------------------
// Posix helpers
//-----------------------------------------------------------------------------
#ifdef POSIX
	#include <alloca.h>
	#include <unistd.h>
	#include <signal.h>
	#include <time.h>

	#ifndef _alloca
	#define _alloca alloca
	#endif

	#define _stricmp strcasecmp
	#define stricmp strcasecmp
	#define _strnicmp strncasecmp
	#define strnicmp strncasecmp
	#define _vsnprintf vsnprintf
	#define _snprintf snprintf
	#define _mkdir(dir) mkdir(dir, S_IRWXU | S_IRWXG | S_IRWXO)
	#define _getcwd getcwd
	#define _atoi64 atoll
	#define _wtoi(x) wcstol(x, NULL, 10)
#endif

#include <malloc.h>

//-----------------------------------------------------------------------------
// Used for dll loading - standalone does not load DLLs
//-----------------------------------------------------------------------------
typedef void *CSysModule;

//-----------------------------------------------------------------------------
// Valve-style min/max
//-----------------------------------------------------------------------------
#ifndef MIN
#define MIN( a, b ) ( ( (a) < (b) ) ? (a) : (b) )
#endif
#ifndef MAX
#define MAX( a, b ) ( ( (a) > (b) ) ? (a) : (b) )
#endif

#ifndef V_min
#define V_min( a, b ) MIN( a, b )
#endif
#ifndef V_max
#define V_max( a, b ) MAX( a, b )
#endif

// Valve code uses bare min/max throughout.
// These macros conflict with std::min/max in C++ STL headers.
// Solution: Include ALL C++ STL headers we need BEFORE defining these macros.
#include <algorithm>
#include <cstdlib>
#include <cstring>
#include <cstdio>
#include <cstdarg>
#include <climits>
#include <cfloat>
#include <cmath>
#include <random>
#include <functional>
#include <vector>
#include <string>
#include <limits>

// Now safe to define min/max macros
#ifdef min
#undef min
#endif
#ifdef max
#undef max
#endif
#define min( a, b ) ( ( (a) < (b) ) ? (a) : (b) )
#define max( a, b ) ( ( (a) > (b) ) ? (a) : (b) )

template< class T >
inline T clamp( T const &val, T const &minVal, T const &maxVal )
{
	if( val < minVal )
		return minVal;
	else if( val > maxVal )
		return maxVal;
	else
		return val;
}

//-----------------------------------------------------------------------------
// Valve-style swap
//-----------------------------------------------------------------------------
template <class T>
inline void V_swap( T& x, T& y )
{
	T temp = x;
	x = y;
	y = temp;
}

//-----------------------------------------------------------------------------
// Feature flags that are not relevant for standalone
//-----------------------------------------------------------------------------
#define NEW_SOFTWARE_LIGHTING

//-----------------------------------------------------------------------------
// RESTRICT keyword
//-----------------------------------------------------------------------------
#ifndef RESTRICT
	#if defined(COMPILER_GCC) || defined(COMPILER_CLANG)
		#define RESTRICT __restrict__
	#elif defined(_MSC_VER)
		#define RESTRICT __restrict
	#else
		#define RESTRICT
	#endif
#endif

//-----------------------------------------------------------------------------
// MAKEID - creates an integer from 4 chars
//-----------------------------------------------------------------------------
#ifndef MAKEID
#define MAKEID(d,c,b,a)					( ((int)(a) << 24) | ((int)(b) << 16) | ((int)(c) << 8) | ((int)(d)) )
#endif

//-----------------------------------------------------------------------------
// SCANF_FORMAT_STRING - SAL annotation for scanf
//-----------------------------------------------------------------------------
#ifndef SCANF_FORMAT_STRING
#define SCANF_FORMAT_STRING
#endif

//-----------------------------------------------------------------------------
// DECLARE_POINTER_HANDLE - creates a type-safe handle from void*
//-----------------------------------------------------------------------------
#ifndef DECLARE_POINTER_HANDLE
#define DECLARE_POINTER_HANDLE( name ) typedef struct name##__tag *name
#endif

//-----------------------------------------------------------------------------
// Alignment macros used by vector classes
//-----------------------------------------------------------------------------
#ifndef ALIGN8
#define ALIGN8
#endif
#ifndef ALIGN8_POST
#define ALIGN8_POST
#endif
#ifndef SINGLE_INHERITANCE
#define SINGLE_INHERITANCE
#endif

//-----------------------------------------------------------------------------
// VALVE_RAND_MAX
//-----------------------------------------------------------------------------
#ifndef VALVE_RAND_MAX
#define VALVE_RAND_MAX 0x7fff
#endif

//-----------------------------------------------------------------------------
// IsFinite / FloatMakePositive / fpmax
//-----------------------------------------------------------------------------
#include <cmath>
#ifndef IsFinite
#define IsFinite( x ) std::isfinite( x )
#endif
inline float FloatMakePositive( float f ) { return fabsf( f ); }
inline float fpmax( float a, float b ) { return a > b ? a : b; }
inline float fpmin( float a, float b ) { return a < b ? a : b; }

//-----------------------------------------------------------------------------
// Valve-style inline helpers for the Source Engine builds
// These are needed by various tier1 headers
//-----------------------------------------------------------------------------
#ifndef STATIC_TIER0
	#define STATIC_TIER0 1
#endif

//-----------------------------------------------------------------------------
// Aligned memory allocation for POSIX
//-----------------------------------------------------------------------------
#ifdef POSIX
inline void *_aligned_malloc( size_t size, size_t alignment )
{
	void *ptr = NULL;
	posix_memalign( &ptr, alignment, size );
	return ptr;
}

inline void _aligned_free( void *ptr )
{
	free( ptr );
}
#endif

//-----------------------------------------------------------------------------
// Valve macros used by various controls
//-----------------------------------------------------------------------------
#ifndef assert_cast
#define assert_cast static_cast
#endif

//-----------------------------------------------------------------------------
// CValidator - validation system (standalone: no-op)
//-----------------------------------------------------------------------------
class CValidator
{
public:
	void Push( const char*, void*, const char* ) {}
	void Pop() {}
	void ClaimMemory( void* ) {}
};
#define DECLARE_VALIDATOR()
#define IMPLEMENT_VALIDATOR( className )

#ifndef stackalloc
#define stackalloc( size ) alloca( size )
#endif

#ifndef _snwprintf
#define _snwprintf swprintf
#endif

#ifndef DEG2RAD
#define DEG2RAD( x ) ( (float)(x) * (float)(M_PI / 180.0f) )
#endif

#ifndef M_PI
#define M_PI 3.14159265358979323846
#endif

// COPY_ALL_CHARACTERS used by strtools
#ifndef COPY_ALL_CHARACTERS
#define COPY_ALL_CHARACTERS -1
#endif

//-----------------------------------------------------------------------------
// POSIX equivalents of Windows string functions
//-----------------------------------------------------------------------------
#ifdef POSIX
	#ifndef strncpy_s
	inline void strncpy_s( char *dest, size_t destSize, const char *src, size_t count )
	{
		strncpy( dest, src, destSize - 1 );
		dest[destSize - 1] = '\0';
	}
	#endif

	#ifndef wcsicmp
	#define wcsicmp wcscasecmp
	#define _wcsicmp wcscasecmp
	#endif

	#ifndef _wcsnicmp
	#define _wcsnicmp wcsncasecmp
	#endif
#endif

//-----------------------------------------------------------------------------
// stackfree - counterpart to stackalloc (no-op since alloca auto-frees)
//-----------------------------------------------------------------------------
#ifndef stackfree
#define stackfree( ptr )
#endif

//-----------------------------------------------------------------------------
// Approach - interpolation function used by RotatingProgressBar
//-----------------------------------------------------------------------------
inline float Approach( float target, float value, float speed )
{
	float delta = target - value;
	if ( delta > speed )
		value += speed;
	else if ( delta < -speed )
		value -= speed;
	else
		value = target;
	return value;
}

//-----------------------------------------------------------------------------
// Byte swapping helpers (standalone: no-op on little-endian)
//-----------------------------------------------------------------------------
#ifndef LittleDWord
#define LittleDWord( val ) ( val )
#endif
#ifndef LittleWord
#define LittleWord( val ) ( val )
#endif
#ifndef LittleFloat
#define LittleFloat( val ) ( val )
#endif
#ifndef BigDWord
inline unsigned int BigDWord( unsigned int val )
{
	return __builtin_bswap32( val );
}
#endif

//-----------------------------------------------------------------------------
// Valve-style Min/Max (capital M, used in tier1 code)
//-----------------------------------------------------------------------------
#ifndef Min
#define Min( a, b ) min( a, b )
#endif
#ifndef Max
#define Max( a, b ) max( a, b )
#endif

//-----------------------------------------------------------------------------
// Assert helpers used by strtools.cpp
//-----------------------------------------------------------------------------
//-----------------------------------------------------------------------------
// V_mem* / Q_mem* functions (used by utlbuffer, byteswap, strtools)
//          These are debug-wrapped versions of standard mem functions.
//          In standalone, just map to standard functions directly.
//-----------------------------------------------------------------------------
// NOTE: Do NOT define V_memcpy/V_memset/etc as macros here.
// strtools.h defines them as inline functions that call memcpy/memset.
// If we macro V_memcpy->memcpy here, the inline function name gets replaced,
// creating a recursive memcpy->memcpy loop (stack overflow).
// Q_ versions are safe because strtools.h remaps them to V_ inline functions.
#ifndef Q_memset
#define Q_memset memset
#endif
#ifndef Q_memcpy
#define Q_memcpy memcpy
#endif
#ifndef Q_memcmp
#define Q_memcmp memcmp
#endif

//-----------------------------------------------------------------------------
// POSIX equivalents of more Windows functions
//-----------------------------------------------------------------------------
#ifdef POSIX
#ifndef _chdir
#define _chdir chdir
#endif
#endif

//-----------------------------------------------------------------------------
// Plat_localtime
//-----------------------------------------------------------------------------
#ifndef Plat_localtime
inline struct tm *Plat_localtime( const time_t *timep, struct tm *result )
{
	return localtime_r( timep, result );
}
#endif

#ifndef AssertValidWritePtr
#define AssertValidWritePtr( ... )
#endif
#ifndef AssertValidReadPtr
#define AssertValidReadPtr( ... )
#endif
#ifndef AssertValidStringPtr
#define AssertValidStringPtr( ... )
#endif

inline void COM_TimestampedLog( char const *fmt, ... ) {}
#endif // PLATFORM_H
