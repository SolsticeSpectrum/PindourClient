//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone interface system.
//          Self-contained replacement for Source Engine tier1/interface.h.
//          Preserves the IBaseInterface, CreateInterfaceFn, and
//          EXPOSE_SINGLE_INTERFACE macros that VGUI2 depends on.
//          No DLL loading - all interfaces are statically linked.
//
// $NoKeywords: $
//
//=============================================================================//

#ifndef INTERFACE_H
#define INTERFACE_H

#ifdef _WIN32
#pragma once
#endif

#include "tier0/platform.h"

//-----------------------------------------------------------------------------
// Interface return status
//-----------------------------------------------------------------------------
enum
{
	IFACE_OK = 0,
	IFACE_FAILED
};

//-----------------------------------------------------------------------------
// IBaseInterface - all interfaces derive from this
//-----------------------------------------------------------------------------
class IBaseInterface
{
public:
	virtual ~IBaseInterface() {}
};

//-----------------------------------------------------------------------------
// CreateInterfaceFn - factory function type
//-----------------------------------------------------------------------------
typedef void* (*CreateInterfaceFn)( const char *pName, int *pReturnCode );
typedef void* (*InstantiateInterfaceFn)();

//-----------------------------------------------------------------------------
// InterfaceReg - interface registration
//          In standalone mode, we use a simple linked list of registrations.
//          CreateInterface walks the list to find the requested interface.
//-----------------------------------------------------------------------------
class InterfaceReg
{
public:
	InterfaceReg( InstantiateInterfaceFn fn, const char *pName )
		: m_CreateFn( fn ), m_pName( pName ), m_pNext( s_pInterfaceRegs )
	{
		s_pInterfaceRegs = this;
	}

	InstantiateInterfaceFn	m_CreateFn;
	const char				*m_pName;
	InterfaceReg			*m_pNext;

	static InterfaceReg		*s_pInterfaceRegs;
};

//-----------------------------------------------------------------------------
// CreateInterface - the main factory function
//          Searches the registration list for a matching interface name.
//-----------------------------------------------------------------------------
inline void *CreateInterface( const char *pName, int *pReturnCode )
{
	for ( InterfaceReg *pCur = InterfaceReg::s_pInterfaceRegs; pCur; pCur = pCur->m_pNext )
	{
		if ( strcmp( pCur->m_pName, pName ) == 0 )
		{
			if ( pReturnCode )
				*pReturnCode = IFACE_OK;
			return pCur->m_CreateFn();
		}
	}

	if ( pReturnCode )
		*pReturnCode = IFACE_FAILED;
	return NULL;
}

//-----------------------------------------------------------------------------
// Helper to search multiple factory functions
//-----------------------------------------------------------------------------
inline void *InitializeInterface( const char *pInterfaceName, CreateInterfaceFn *pFactoryList, int nFactoryCount )
{
	for ( int i = 0; i < nFactoryCount; i++ )
	{
		if ( pFactoryList[i] )
		{
			void *pInterface = pFactoryList[i]( pInterfaceName, NULL );
			if ( pInterface )
				return pInterface;
		}
	}
	return NULL;
}

//-----------------------------------------------------------------------------
// EXPOSE_INTERFACE macros
//          These register interface implementations at static init time.
//          In standalone mode, they create a global InterfaceReg instance.
//-----------------------------------------------------------------------------

// Expose a class as a singleton interface
#define EXPOSE_SINGLE_INTERFACE_GLOBALVAR( className, interfaceName, versionName, globalVarName ) \
	static void* __Create##className##interfaceName##_interface() { return static_cast<interfaceName *>( &globalVarName ); } \
	static InterfaceReg __g_Create##className##interfaceName##_reg( __Create##className##interfaceName##_interface, versionName );

#define EXPOSE_SINGLE_INTERFACE( className, interfaceName, versionName ) \
	static className __g_##className##_singleton; \
	EXPOSE_SINGLE_INTERFACE_GLOBALVAR( className, interfaceName, versionName, __g_##className##_singleton )

// Expose a class that creates a new instance each time
#define EXPOSE_INTERFACE_FN( fnName, interfaceName, versionName ) \
	static InterfaceReg __g_Create##interfaceName##_reg( fnName, versionName );

#define EXPOSE_INTERFACE( className, interfaceName, versionName ) \
	static void *__Create##className##_interface() { return static_cast<interfaceName *>( new className ); } \
	static InterfaceReg __g_Create##className##_reg( __Create##className##_interface, versionName );

//-----------------------------------------------------------------------------
// DLL/module loading - standalone implementations
//          In standalone mode, we don't load DLLs. These are provided
//          for code that calls them, but they return the local factory.
//-----------------------------------------------------------------------------
inline CreateInterfaceFn Sys_GetFactory( CSysModule * ) { return CreateInterface; }
inline CreateInterfaceFn Sys_GetFactoryThis() { return CreateInterface; }
inline CSysModule *Sys_LoadModule( const char * ) { return NULL; }
inline void Sys_UnloadModule( CSysModule * ) {}

//-----------------------------------------------------------------------------
// PLATFORM_INTERFACE declarations used by some headers
//-----------------------------------------------------------------------------
#define CREATEINTERFACE_PROCNAME "CreateInterface"

#endif // INTERFACE_H
