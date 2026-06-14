//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone debug/spew system.
//          Self-contained replacement for Source Engine tier0/dbg.h.
//          Implements Msg, Warning, Error, Assert as real functions
//          using printf/fprintf/assert.
//
// $NoKeywords: $
//
//=============================================================================//
#ifndef DBG_H
#define DBG_H

#ifdef _WIN32
#pragma once
#endif

#include "tier0/basetypes.h"
#include "tier0/platform.h"
#include <math.h>
#include <stdio.h>
#include <stdarg.h>
#include <assert.h>

//-----------------------------------------------------------------------------
// dll export - standalone builds are always static
//-----------------------------------------------------------------------------
#define DBG_INTERFACE	extern
#define DBG_OVERLOAD
#define DBG_CLASS

//-----------------------------------------------------------------------------
// Forward declarations
//-----------------------------------------------------------------------------
class Color;

//-----------------------------------------------------------------------------
// Spew types
//-----------------------------------------------------------------------------
enum SpewType_t
{
	SPEW_MESSAGE = 0,
	SPEW_WARNING,
	SPEW_ASSERT,
	SPEW_ERROR,
	SPEW_LOG,

	SPEW_TYPE_COUNT
};

enum SpewRetval_t
{
	SPEW_DEBUGGER = 0,
	SPEW_CONTINUE,
	SPEW_ABORT
};

/* type of externally defined function used to display debug spew */
typedef SpewRetval_t (*SpewOutputFunc_t)( SpewType_t spewType, const tchar *pMsg );

//-----------------------------------------------------------------------------
// Spew output control
//-----------------------------------------------------------------------------
inline void SpewOutputFunc( SpewOutputFunc_t ) {}
inline SpewOutputFunc_t GetSpewOutputFunc( void ) { return NULL; }
inline void SpewActivate( const tchar*, int ) {}
inline bool IsSpewActive( const tchar*, int ) { return false; }

//-----------------------------------------------------------------------------
// Core spew functions - real implementations using fprintf
//-----------------------------------------------------------------------------
inline void Msg( PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void Msg( const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void MsgV( const tchar *pMsg, va_list arglist )
{
	vfprintf( stdout, pMsg, arglist );
}

inline void DMsg( const tchar*, int, PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 3, 4 );
inline void DMsg( const tchar*, int, const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void Warning( PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void Warning( const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	fprintf( stderr, "[Warning] " );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
}

inline void WarningV( const tchar *pMsg, va_list arglist )
{
	fprintf( stderr, "[Warning] " );
	vfprintf( stderr, pMsg, arglist );
}

inline void DWarning( const tchar*, int, PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 3, 4 );
inline void DWarning( const tchar*, int, const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	fprintf( stderr, "[Warning] " );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
}

inline void Log( PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void Log( const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void DLog( const tchar*, int, PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 3, 4 );
inline void DLog( const tchar*, int, const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void LogV( const tchar *pMsg, va_list arglist )
{
	vfprintf( stdout, pMsg, arglist );
}

inline void Error( PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void Error( const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	fprintf( stderr, "[Error] " );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
	fflush( stderr );
	abort();
}

inline void ErrorV( const tchar *pMsg, va_list arglist )
{
	fprintf( stderr, "[Error] " );
	vfprintf( stderr, pMsg, arglist );
	fflush( stderr );
	abort();
}

inline SpewRetval_t ColorSpewMessage( SpewType_t, const Color*, PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 3, 4 );
inline SpewRetval_t ColorSpewMessage( SpewType_t, const Color*, const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
	return SPEW_CONTINUE;
}

//-----------------------------------------------------------------------------
// DevMsg family - used throughout VGUI2 with a "level" parameter
//-----------------------------------------------------------------------------
inline void DevMsg( int, PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 2, 3 );
inline void DevMsg( int, const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void DevWarning( int, PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 2, 3 );
inline void DevWarning( int, const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	fprintf( stderr, "[DevWarning] " );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
}

inline void DevLog( int, PRINTF_FORMAT_STRING const tchar *pMsg, ... ) FMTFUNCTION( 2, 3 );
inline void DevLog( int, const tchar *pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

// Single-param DevMsg used in some places
inline void DevMsg( PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void DevMsg( const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void DevWarning( PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void DevWarning( const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	fprintf( stderr, "[DevWarning] " );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
}

//-----------------------------------------------------------------------------
// ConMsg/ConDMsg - console message variants used by some controls
//-----------------------------------------------------------------------------
inline void ConMsg( PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void ConMsg( const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void ConDMsg( PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void ConDMsg( const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

inline void ConWarning( PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 1, 2 );
inline void ConWarning( const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	fprintf( stderr, "[ConWarning] " );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
}

//-----------------------------------------------------------------------------
// NetMsg used by some Source Engine code
//-----------------------------------------------------------------------------
inline void NetMsg( int, PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 2, 3 );
inline void NetMsg( int, const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stdout, pMsg, argList );
	va_end( argList );
}

//-----------------------------------------------------------------------------
// Assert support functions
//-----------------------------------------------------------------------------
inline void _SpewInfo( SpewType_t, const tchar*, int ) {}
inline SpewRetval_t _SpewMessage( PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 1, 2 );
inline SpewRetval_t _SpewMessage( const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
	return SPEW_DEBUGGER;
}

inline SpewRetval_t _DSpewMessage( const tchar*, int, PRINTF_FORMAT_STRING const tchar* pMsg, ... ) FMTFUNCTION( 3, 4 );
inline SpewRetval_t _DSpewMessage( const tchar*, int, const tchar* pMsg, ... )
{
	va_list argList;
	va_start( argList, pMsg );
	vfprintf( stderr, pMsg, argList );
	va_end( argList );
	return SPEW_DEBUGGER;
}

inline void _ExitOnFatalAssert( const tchar*, int ) { abort(); }
inline bool ShouldUseNewAssertDialog() { return false; }
inline bool DoNewAssertDialog( const tchar*, int, const tchar* ) { return true; }
inline bool AreAllAssertsDisabled() { return false; }
inline void SetAllAssertsDisabled( bool ) {}
inline bool HushAsserts() { return false; }

typedef void (*AssertFailedNotifyFunc_t)( const char *pchFile, int nLine, const char *pchMessage );
inline void SetAssertFailedNotifyFunc( AssertFailedNotifyFunc_t ) {}
inline void CallAssertFailedNotifyFunc( const char*, int, const char* ) {}

//-----------------------------------------------------------------------------
// CDbgFmtMsg - printf-style message formatter used by Assert macros
//-----------------------------------------------------------------------------
class CDbgFmtMsg
{
public:
	CDbgFmtMsg( PRINTF_FORMAT_STRING const tchar *pszFormat, ... )
	{
		va_list argList;
		va_start( argList, pszFormat );
		vsnprintf( m_szBuf, sizeof(m_szBuf), pszFormat, argList );
		va_end( argList );
	}

	operator const tchar *() const { return m_szBuf; }

private:
	tchar m_szBuf[1024];
};

//-----------------------------------------------------------------------------
// Assert macros
//
// These implement real assertion checking with file/line reporting.
// In debug builds, assertions fire and print diagnostics.
// In release builds, they are compiled out.
//-----------------------------------------------------------------------------

#define  _AssertMsg( _exp, _msg, _executeExp, _bFatal )	\
	do {												\
		if (!(_exp)) 									\
		{ 												\
			fprintf( stderr, "Assert failed: %s\n  File: %s, Line: %d\n  %s\n", \
				#_exp, __FILE__, __LINE__, (const char*)(_msg) ); \
			_executeExp; 								\
			if ( _bFatal )								\
			{											\
				abort();								\
			}											\
		}												\
	} while (0)

#define  _AssertMsgOnce( _exp, _msg, _bFatal ) \
	do {												\
		static bool fAsserted;							\
		if (!fAsserted )								\
		{ 												\
			_AssertMsg( _exp, _msg, (fAsserted = true), _bFatal );	\
		}												\
	} while (0)

//-----------------------------------------------------------------------------
// AssertFatal - always terminates
//-----------------------------------------------------------------------------
#define  AssertFatal( _exp )									_AssertMsg( _exp, _T("Assertion Failed: ") _T(#_exp), ((void)0), true )
#define  AssertFatalOnce( _exp )								_AssertMsgOnce( _exp, _T("Assertion Failed: ") _T(#_exp), true )
#define  AssertFatalMsg( _exp, _msg, ... )						_AssertMsg( _exp, (const tchar *)CDbgFmtMsg( _msg, ##__VA_ARGS__ ), ((void)0), true )
#define  AssertFatalMsgOnce( _exp, _msg )						_AssertMsgOnce( _exp, _msg, true )
#define  AssertFatalFunc( _exp, _f )							_AssertMsg( _exp, _T("Assertion Failed: ") _T(#_exp), _f, true )
#define  AssertFatalEquals( _exp, _expectedValue )				AssertFatalMsg2( (_exp) == (_expectedValue), _T("Expected %d but got %d!"), (_expectedValue), (_exp) )
#define  AssertFatalFloatEquals( _exp, _expectedValue, _tol )   AssertFatalMsg2( fabs((_exp) - (_expectedValue)) <= (_tol), _T("Expected %f but got %f!"), (_expectedValue), (_exp) )
#define  VerifyFatal( _exp )									AssertFatal( _exp )
#define  VerifyEqualsFatal( _exp, _expectedValue )				AssertFatalEquals( _exp, _expectedValue )

#define  AssertFatalMsg1( _exp, _msg, a1 )									AssertFatalMsg( _exp, _msg, a1 )
#define  AssertFatalMsg2( _exp, _msg, a1, a2 )								AssertFatalMsg( _exp, _msg, a1, a2 )
#define  AssertFatalMsg3( _exp, _msg, a1, a2, a3 )							AssertFatalMsg( _exp, _msg, a1, a2, a3 )
#define  AssertFatalMsg4( _exp, _msg, a1, a2, a3, a4 )						AssertFatalMsg( _exp, _msg, a1, a2, a3, a4 )
#define  AssertFatalMsg5( _exp, _msg, a1, a2, a3, a4, a5 )					AssertFatalMsg( _exp, _msg, a1, a2, a3, a4, a5 )
#define  AssertFatalMsg6( _exp, _msg, a1, a2, a3, a4, a5, a6 )				AssertFatalMsg( _exp, _msg, a1, a2, a3, a4, a5, a6 )
#define  AssertFatalMsg7( _exp, _msg, a1, a2, a3, a4, a5, a6, a7 )			AssertFatalMsg( _exp, _msg, a1, a2, a3, a4, a5, a6, a7 )
#define  AssertFatalMsg8( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8 )		AssertFatalMsg( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8 )
#define  AssertFatalMsg9( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8, a9 )	AssertFatalMsg( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8, a9 )

//-----------------------------------------------------------------------------
// Assert - survivable errors, compiled in for debug builds
//-----------------------------------------------------------------------------
#ifdef _DEBUG

#define  Assert( _exp )           							_AssertMsg( _exp, _T("Assertion Failed: ") _T(#_exp), ((void)0), false )
#define  AssertMsg( _exp, _msg, ... )  						_AssertMsg( _exp, (const tchar *)CDbgFmtMsg( _msg, ##__VA_ARGS__ ), ((void)0), false )
#define  AssertOnce( _exp )       							_AssertMsgOnce( _exp, _T("Assertion Failed: ") _T(#_exp), false )
#define  AssertMsgOnce( _exp, _msg )  						_AssertMsgOnce( _exp, _msg, false )
#define  AssertFunc( _exp, _f )   							_AssertMsg( _exp, _T("Assertion Failed: ") _T(#_exp), _f, false )
#define  AssertEquals( _exp, _expectedValue )              	AssertMsg2( (_exp) == (_expectedValue), _T("Expected %d but got %d!"), (_expectedValue), (_exp) )
#define  AssertFloatEquals( _exp, _expectedValue, _tol )  	AssertMsg2( fabs((_exp) - (_expectedValue)) <= (_tol), _T("Expected %f but got %f!"), (_expectedValue), (_exp) )
#define  Verify( _exp )           							Assert( _exp )
#define  VerifyMsg1( _exp, _msg, a1 )						AssertMsg1( _exp, _msg, a1 )
#define  VerifyMsg2( _exp, _msg, a1, a2 )					AssertMsg2( _exp, _msg, a1, a2 )
#define  VerifyMsg3( _exp, _msg, a1, a2, a3 )				AssertMsg3( _exp, _msg, a1, a2, a3 )
#define  VerifyEquals( _exp, _expectedValue )           	AssertEquals( _exp, _expectedValue )
#define  DbgVerify( _exp )           						Assert( _exp )
#define  DbgAssert( _exp )									Assert( _exp )

#else // _DEBUG

#define  Assert( _exp )										((void)0)
#define  AssertOnce( _exp )									((void)0)
#define  AssertMsg( _exp, _msg, ... )						((void)0)
#define  AssertMsgOnce( _exp, _msg )						((void)0)
#define  AssertFunc( _exp, _f )								((void)0)
#define  AssertEquals( _exp, _expectedValue )				((void)0)
#define  AssertFloatEquals( _exp, _expectedValue, _tol )	((void)0)
#define  Verify( _exp )										(_exp)
#define  VerifyMsg1( _exp, _msg, a1 )						(_exp)
#define  VerifyMsg2( _exp, _msg, a1, a2 )					(_exp)
#define  VerifyMsg3( _exp, _msg, a1, a2, a3 )				(_exp)
#define  VerifyEquals( _exp, _expectedValue )           	(_exp)
#define  DbgVerify( _exp )									(_exp)
#define  DbgAssert( _exp )									((void)0)

#endif // _DEBUG

// Source2 compatibility
#define AssertDbg( X ) DbgAssert( X )

#define  AssertMsg1( _exp, _msg, a1 )									AssertMsg( _exp, _msg, a1 )
#define  AssertMsg2( _exp, _msg, a1, a2 )								AssertMsg( _exp, _msg, a1, a2 )
#define  AssertMsg3( _exp, _msg, a1, a2, a3 )							AssertMsg( _exp, _msg, a1, a2, a3 )
#define  AssertMsg4( _exp, _msg, a1, a2, a3, a4 )						AssertMsg( _exp, _msg, a1, a2, a3, a4 )
#define  AssertMsg5( _exp, _msg, a1, a2, a3, a4, a5 )					AssertMsg( _exp, _msg, a1, a2, a3, a4, a5 )
#define  AssertMsg6( _exp, _msg, a1, a2, a3, a4, a5, a6 )				AssertMsg( _exp, _msg, a1, a2, a3, a4, a5, a6 )
#define  AssertMsg7( _exp, _msg, a1, a2, a3, a4, a5, a6, a7 )			AssertMsg( _exp, _msg, a1, a2, a3, a4, a5, a6, a7 )
#define  AssertMsg8( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8 )		AssertMsg( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8 )
#define  AssertMsg9( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8, a9 )	AssertMsg( _exp, _msg, a1, a2, a3, a4, a5, a6, a7, a8, a9 )

// The Always version is defined even in release
#define  AssertAlways( _exp )           							_AssertMsg( _exp, _T("Assertion Failed: ") _T(#_exp), ((void)0), false )
#define  AssertMsgAlways( _exp, _msg )  							_AssertMsg( _exp, _msg, ((void)0), false )

//-----------------------------------------------------------------------------
// Stringify helpers
//-----------------------------------------------------------------------------
#define V_STRINGIFY_INTERNAL(x) #x
#define V_STRINGIFY(x) V_STRINGIFY_INTERNAL(x)

#define FILE_LINE_FUNCTION_STRING __FILE__ "(" V_STRINGIFY(__LINE__) "):" __FUNCTION__ ":"
#define FILE_LINE_STRING __FILE__ "(" V_STRINGIFY(__LINE__) "):"
#define FUNCTION_LINE_STRING __FUNCTION__ "(" V_STRINGIFY(__LINE__) "): "

//-----------------------------------------------------------------------------
// ErrorIfNot - runtime assert that calls Error
//-----------------------------------------------------------------------------
#define ErrorIfNot( condition, msg ) \
	if ( condition )		\
		;					\
	else 					\
	{						\
		Error msg;			\
	}

//-----------------------------------------------------------------------------
// DBG_CODE / DBG_DCODE - conditional code execution
//-----------------------------------------------------------------------------
#ifdef _DEBUG
	#define DBG_CODE( _code )            if (1) { _code } else {}
	#define DBG_DCODE( _g, _l, _code )   if (1) { _code } else {}
	#define DBG_BREAK()                  DebuggerBreak()
#else
	#define DBG_CODE( _code )            ((void)0)
	#define DBG_DCODE( _g, _l, _code )   ((void)0)
	#define DBG_BREAK()                  ((void)0)
#endif

//-----------------------------------------------------------------------------
// MEM_ALLOC_CREDIT macros - standalone no-ops
//-----------------------------------------------------------------------------
#define MEM_ALLOC_CREDIT()
#define MEM_ALLOC_CREDIT_( tag )
#define MEM_ALLOC_CREDIT_CLASS()
#define MEM_ALLOC_CREDIT_FUNCTION()
#define MEM_ALLOC_CLASSNAME( type ) ((const char *)0)
#define MemAlloc_PushAllocDbgInfo( pszFile, line )
#define MemAlloc_PopAllocDbgInfo()

//-----------------------------------------------------------------------------
// DBGFLAG_STRINGS - enables string tracking in debug
//-----------------------------------------------------------------------------
#ifdef _DEBUG
	#define DBGFLAG_STRINGS
#endif

#endif // DBG_H
