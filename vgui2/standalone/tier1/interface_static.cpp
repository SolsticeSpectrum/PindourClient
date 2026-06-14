//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone interface registration and filesystem global.
//
// $NoKeywords: $
//=============================================================================//

#include "tier1/interface.h"
#include "filesystem.h"

// InterfaceReg linked list head
InterfaceReg *InterfaceReg::s_pInterfaceRegs = nullptr;

// Global filesystem pointer used by Scheme, Bitmap, AnimationController
IBaseFileSystem *g_pFullFileSystem = nullptr;

// Global sort context used by CUtlSortVector
void *g_pUtlSortVectorQSortContext = nullptr;

//-----------------------------------------------------------------------------
// KeyValuesSystem() implementation
//          KeyValues.cpp calls this to get the symbol table and memory pool.
//          Standalone: simple implementation using CUtlVector for strings.
//-----------------------------------------------------------------------------
#include <vstdlib/IKeyValuesSystem.h>
#include "tier0/dbg.h"
#include "tier1/utlvector.h"

class CStandaloneKeyValuesSystem : public IKeyValuesSystem
{
public:
	CStandaloneKeyValuesSystem() { m_strings.AddToTail( '\0' ); }

	virtual void RegisterSizeofKeyValues( int size ) { m_kvSize = size; }

	virtual void *AllocKeyValuesMemory( int size )
	{
		return malloc( size );
	}

	virtual void FreeKeyValuesMemory( void *pMem )
	{
		free( pMem );
	}

	virtual HKeySymbol GetSymbolForString( const char *name, bool bCreate = true )
	{
		if ( !name ) return INVALID_KEY_SYMBOL;

		// Search existing
		const char *base = m_strings.Base();
		int pos = 1; // skip initial null
		while ( pos < m_strings.Count() )
		{
			if ( stricmp( &base[pos], name ) == 0 )
				return (HKeySymbol)pos;
			pos += strlen( &base[pos] ) + 1;
		}

		if ( !bCreate )
			return INVALID_KEY_SYMBOL;

		// Add new
		HKeySymbol sym = (HKeySymbol)m_strings.Count();
		int len = strlen( name ) + 1;
		m_strings.AddMultipleToTail( len, name );
		return sym;
	}

	virtual const char *GetStringForSymbol( HKeySymbol symbol )
	{
		if ( symbol < 0 || symbol >= m_strings.Count() )
			return "";
		return &m_strings[symbol];
	}

	virtual void AddKeyValuesToMemoryLeakList( void *, HKeySymbol ) {}
	virtual void RemoveKeyValuesFromMemoryLeakList( void * ) {}
	virtual void AddFileKeyValuesToCache( const KeyValues *, const char *, const char * ) {}
	virtual bool LoadFileKeyValuesFromCache( KeyValues *, const char *, const char *, IBaseFileSystem * ) const { return false; }
	virtual void InvalidateCache() {}
	virtual void InvalidateCacheForFile( const char *, const char * ) {}

private:
	CUtlVector<char> m_strings;
	int m_kvSize = 0;
};

IKeyValuesSystem *KeyValuesSystem()
{
	static CStandaloneKeyValuesSystem s_kvSystem;
	return &s_kvSystem;
}

//-----------------------------------------------------------------------------
// Missing function stubs needed by strtools.cpp and KeyValues.cpp
//-----------------------------------------------------------------------------
#include "tier1/strtools.h"

int Q_UTF8ToUChar32( const char *, unsigned int &out, bool &err )
{
	out = 0; err = true; return 0;
}

int Q_UTF8CharsToUTF32( const char *, int, unsigned int *out, int outLen, EStringConvertErrorPolicy )
{
	if ( out && outLen > 0 ) out[0] = 0;
	return 0;
}

int Q_UTF32ToUTF8( const unsigned int *, char *out, int outLen, EStringConvertErrorPolicy )
{
	if ( out && outLen > 0 ) out[0] = 0;
	return 0;
}

int Q_UTF8ToUTF32( const char *, unsigned int *out, int outLen, EStringConvertErrorPolicy )
{
	if ( out && outLen > 0 ) out[0] = 0;
	return 0;
}

double Plat_FloatTime()
{
	struct timespec ts;
	clock_gettime( CLOCK_MONOTONIC, &ts );
	return ts.tv_sec + ts.tv_nsec / 1000000000.0;
}

//-----------------------------------------------------------------------------
// CUtlString missing method implementations
//-----------------------------------------------------------------------------
#include "tier1/utlstring.h"

const char *CUtlString::Get() const
{
	return m_pString ? m_pString : "";
}

CUtlString &CUtlString::operator+=( const char *rhs )
{
	if ( rhs && *rhs )
	{
		int curLen = m_pString ? (int)strlen( m_pString ) : 0;
		int rhsLen = (int)strlen( rhs );
		char *pNew = new char[curLen + rhsLen + 1];
		if ( m_pString )
			memcpy( pNew, m_pString, curLen );
		memcpy( pNew + curLen, rhs, rhsLen + 1 );
		Set( pNew );
		delete[] pNew;
	}
	return *this;
}

void CUtlString::Set( const char *pValue )
{
	if ( m_pString )
		delete[] m_pString;

	if ( pValue && *pValue )
	{
		int len = (int)strlen( pValue ) + 1;
		m_pString = new char[len];
		memcpy( m_pString, pValue, len );
	}
	else
	{
		m_pString = nullptr;
	}
}

// ConVarRef stubs - not used in standalone
class ConVarRef
{
public:
	ConVarRef( const char * ) : m_valid(false) {}
	bool IsValid() const { return m_valid; }
	float GetFloat() const { return 0; }
	int GetInt() const { return 0; }
	const char *GetString() const { return ""; }
private:
	bool m_valid;
};

// qsort_s - use qsort_r on POSIX
#ifdef POSIX
// qsort_s is Windows, on Linux we just use a global context (single-threaded)
static void *s_qsort_s_context = nullptr;
static int (*s_qsort_s_compare)(void*, const void*, const void*) = nullptr;

static int qsort_s_wrapper(const void *a, const void *b)
{
	return s_qsort_s_compare(s_qsort_s_context, a, b);
}

extern "C" void qsort_s(void *base, size_t num, size_t width,
	int (*compar)(void*, const void*, const void*), void *context)
{
	s_qsort_s_context = context;
	s_qsort_s_compare = compar;
	qsort(base, num, width, qsort_s_wrapper);
}
#endif

// GetProportionalScaledValueEx is defined in Scheme.cpp
