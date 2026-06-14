//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone memory allocation interface.
//          In the Source Engine, this provides a custom memory allocator
//          with debugging, leak tracking, and allocation credits.
//          Standalone: Uses standard malloc/free/realloc.
//
// $NoKeywords: $
//=============================================================================//

#ifndef MEMALLOC_H
#define MEMALLOC_H

#include "tier0/platform.h"
#include <stdlib.h>
#include <string.h>

//-----------------------------------------------------------------------------
// IMemAlloc - memory allocation interface
//          Standalone implementation wraps standard C allocator.
//-----------------------------------------------------------------------------
abstract_class IMemAlloc
{
public:
	virtual void *Alloc( size_t nSize ) = 0;
	virtual void *Realloc( void *pMem, size_t nSize ) = 0;
	virtual void Free( void *pMem ) = 0;
	virtual size_t GetSize( void *pMem ) = 0;
};

//-----------------------------------------------------------------------------
// CStdMemAlloc - standard allocator implementation
//-----------------------------------------------------------------------------
class CStdMemAlloc : public IMemAlloc
{
public:
	virtual void *Alloc( size_t nSize ) { return malloc( nSize ); }
	virtual void *Realloc( void *pMem, size_t nSize ) { return realloc( pMem, nSize ); }
	virtual void Free( void *pMem ) { free( pMem ); }
	virtual size_t GetSize( void *pMem ) { (void)pMem; return 0; }
};

//-----------------------------------------------------------------------------
// Global accessor
//-----------------------------------------------------------------------------
inline IMemAlloc *g_pMemAlloc_Standalone()
{
	static CStdMemAlloc s_StdAlloc;
	return &s_StdAlloc;
}

#define g_pMemAlloc g_pMemAlloc_Standalone()

//-----------------------------------------------------------------------------
// MemAlloc helper functions used throughout VGUI2
//-----------------------------------------------------------------------------
inline void *MemAlloc_Alloc( size_t nSize ) { return malloc( nSize ); }
inline void MemAlloc_Free( void *pMem ) { free( pMem ); }
inline void *MemAlloc_Realloc( void *pMem, size_t nSize ) { return realloc( pMem, nSize ); }

//-----------------------------------------------------------------------------
// MEM_ALLOC_CREDIT macros - no-ops in standalone
//-----------------------------------------------------------------------------
#ifndef MEM_ALLOC_CREDIT
#define MEM_ALLOC_CREDIT()
#define MEM_ALLOC_CREDIT_( tag )
#define MEM_ALLOC_CREDIT_CLASS()
#define MEM_ALLOC_CREDIT_FUNCTION()
#define MEM_ALLOC_CLASSNAME( type ) ((const char *)0)
#define MemAlloc_PushAllocDbgInfo( pszFile, line )
#define MemAlloc_PopAllocDbgInfo()
#endif

//-----------------------------------------------------------------------------
// CopyConstruct / Destruct - placement new/delete helpers
//          Used by CUtlVector for element construction/destruction.
//-----------------------------------------------------------------------------
template <class T>
inline void Construct( T* pMemory )
{
	::new( pMemory ) T;
}

template <class T>
inline void CopyConstruct( T* pMemory, T const& src )
{
	::new( pMemory ) T( src );
}

template <class T>
inline void Destruct( T* pMemory )
{
	pMemory->~T();
}

//-----------------------------------------------------------------------------
// mallocsize - returns usable size of an allocation
//          On Linux, uses malloc_usable_size from malloc.h.
//          Falls back to 0 if unavailable.
//-----------------------------------------------------------------------------
#ifdef POSIX
#include <malloc.h>
inline size_t mallocsize( void *pMem )
{
	return malloc_usable_size( pMem );
}
#elif defined(_WIN32)
#include <malloc.h>
inline size_t mallocsize( void *pMem )
{
	return _msize( pMem );
}
#else
inline size_t mallocsize( void * ) { return 0; }
#endif

//-----------------------------------------------------------------------------
// IUniformRandomStream - used by CUtlVector::Shuffle
//          Standalone: minimal interface, not used by VGUI2.
//-----------------------------------------------------------------------------
abstract_class IUniformRandomStream
{
public:
	virtual int RandomInt( int nMin, int nMax ) = 0;
	virtual float RandomFloat( float flMin = 0.0f, float flMax = 1.0f ) = 0;
};

#endif // MEMALLOC_H
