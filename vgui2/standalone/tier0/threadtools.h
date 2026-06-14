//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone threading primitives.
//          In the Source Engine, these provide cross-platform threading.
//          VGUI2 is single-threaded in our standalone use, so these
//          are lightweight implementations that do the minimum work.
//
// $NoKeywords: $
//=============================================================================//

#ifndef THREADTOOLS_H
#define THREADTOOLS_H

#include "tier0/platform.h"

//-----------------------------------------------------------------------------
// CThreadFastMutex - lightweight mutex
//          VGUI2 standalone runs on a single thread (the render thread),
//          so the mutex is a no-op for performance.
//-----------------------------------------------------------------------------
class CThreadFastMutex
{
public:
	CThreadFastMutex() {}
	void Lock() {}
	void Unlock() {}
	bool TryLock() { return true; }
};

//-----------------------------------------------------------------------------
// CThreadMutex - full mutex
//-----------------------------------------------------------------------------
class CThreadMutex
{
public:
	CThreadMutex() {}
	void Lock() {}
	void Unlock() {}
	bool TryLock() { return true; }
};

//-----------------------------------------------------------------------------
// AUTO_LOCK / AUTO_LOCK_FM - RAII lock guard
//-----------------------------------------------------------------------------
template <class MUTEX_TYPE>
class CAutoLockT
{
public:
	CAutoLockT( MUTEX_TYPE &mutex ) : m_lock( mutex ) { m_lock.Lock(); }
	~CAutoLockT() { m_lock.Unlock(); }
private:
	MUTEX_TYPE &m_lock;
};

typedef CAutoLockT<CThreadFastMutex> CAutoLockFM;

#define AUTO_LOCK( mutex )		CAutoLockT<CThreadFastMutex> UNIQUE_ID(autolock)( mutex )
#define AUTO_LOCK_FM( mutex )	CAutoLockT<CThreadFastMutex> UNIQUE_ID(autolock)( mutex )

// UNIQUE_ID helper
#ifndef UNIQUE_ID
#define _UNIQUE_CAT( a, b )  a##b
#define UNIQUE_ID( prefix ) _UNIQUE_CAT( prefix, __LINE__ )
#endif

//-----------------------------------------------------------------------------
// ThreadId helpers
//-----------------------------------------------------------------------------
typedef unsigned long ThreadId_t;
inline ThreadId_t ThreadGetCurrentId() { return 0; }
inline bool ThreadInMainThread() { return true; }
inline bool ThreadInterlockedAssignIf( long volatile *p, long value, long comperand )
{
	if ( *p == comperand )
	{
		*p = value;
		return true;
	}
	return false;
}

//-----------------------------------------------------------------------------
// Interlocked operations
//          Single-threaded standalone, so these are simple read-modify-write.
//          Multiple overloads provided for compatibility with Source Engine code
//          that passes int32*, long volatile*, etc.
//-----------------------------------------------------------------------------
inline long ThreadInterlockedIncrement( long volatile *p ) { return ++(*p); }
inline long ThreadInterlockedDecrement( long volatile *p ) { return --(*p); }
inline long ThreadInterlockedExchange( long volatile *p, long value ) { long old = *p; *p = value; return old; }
inline long ThreadInterlockedExchangeAdd( long volatile *p, long value ) { long old = *p; *p += value; return old; }
inline long ThreadInterlockedCompareExchange( long volatile *p, long value, long comperand )
{
	long old = *p;
	if ( old == comperand )
		*p = value;
	return old;
}

// int32 overloads (refcount.h passes int32*)
inline int ThreadInterlockedIncrement( int *p ) { return ++(*p); }
inline int ThreadInterlockedDecrement( int *p ) { return --(*p); }
inline int ThreadInterlockedCompareExchange( int *p, int value, int comperand )
{
	int old = *p;
	if ( old == comperand )
		*p = value;
	return old;
}


//-----------------------------------------------------------------------------
// CThreadRWLock - read-write lock
//          Standalone: No-op, single-threaded.
//-----------------------------------------------------------------------------
class CThreadRWLock
{
public:
	void LockForRead() {}
	void UnlockRead() {}
	void LockForWrite() {}
	void UnlockWrite() {}
};

// CThreadSpinRWLock is the same as CThreadRWLock in standalone
typedef CThreadRWLock CThreadSpinRWLock;

//-----------------------------------------------------------------------------
// CAutoLockForRead / CAutoLockForWrite
//-----------------------------------------------------------------------------
class CAutoLockForRead
{
public:
	CAutoLockForRead( CThreadRWLock &lock ) : m_lock( lock ) { m_lock.LockForRead(); }
	~CAutoLockForRead() { m_lock.UnlockRead(); }
private:
	CThreadRWLock &m_lock;
};

class CAutoLockForWrite
{
public:
	CAutoLockForWrite( CThreadRWLock &lock ) : m_lock( lock ) { m_lock.LockForWrite(); }
	~CAutoLockForWrite() { m_lock.UnlockWrite(); }
private:
	CThreadRWLock &m_lock;
};

//-----------------------------------------------------------------------------
// CInterlockedInt / CInterlockedUInt
//          Standalone single-threaded: plain integers
//-----------------------------------------------------------------------------
class CInterlockedInt
{
public:
	CInterlockedInt() : m_value(0) {}
	CInterlockedInt( int val ) : m_value(val) {}
	operator int() const { return m_value; }
	int operator++() { return ++m_value; }
	int operator++(int) { return m_value++; }
	int operator--() { return --m_value; }
	int operator--(int) { return m_value--; }
	int operator=( int val ) { m_value = val; return val; }
	int operator+=( int val ) { m_value += val; return m_value; }
private:
	int m_value;
};

class CInterlockedUInt
{
public:
	CInterlockedUInt() : m_value(0) {}
	CInterlockedUInt( unsigned int val ) : m_value(val) {}
	operator unsigned int() const { return m_value; }
	unsigned int operator++() { return ++m_value; }
	unsigned int operator++(int) { return m_value++; }
	unsigned int operator--() { return --m_value; }
	unsigned int operator=( unsigned int val ) { m_value = val; return val; }
private:
	unsigned int m_value;
};

#endif // THREADTOOLS_H

