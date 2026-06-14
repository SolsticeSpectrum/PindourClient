//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone command line interface.
//          In the Source Engine, this parses argc/argv.
//          In standalone VGUI2, we provide a minimal implementation
//          that returns sensible defaults for all queries.
//
// $NoKeywords: $
//=============================================================================//

#ifndef ICOMMANDLINE_H
#define ICOMMANDLINE_H

#include "tier0/platform.h"

//-----------------------------------------------------------------------------
// Purpose: Interface to command line parameters
//-----------------------------------------------------------------------------
abstract_class ICommandLine
{
public:
	virtual void		CreateCmdLine( const char *commandline ) = 0;
	virtual void		CreateCmdLine( int argc, char **argv ) = 0;
	virtual const char	*GetCmdLine( void ) const = 0;

	virtual	const char	*CheckParm( const char *psz, const char **ppszValue = 0 ) const = 0;
	virtual void		RemoveParm( const char *parm ) = 0;
	virtual void		AppendParm( const char *pszParm, const char *pszValues ) = 0;

	virtual const char	*ParmValue( const char *psz, const char *pDefaultVal = 0 ) const = 0;
	virtual int			ParmValue( const char *psz, int nDefaultVal ) const = 0;
	virtual float		ParmValue( const char *psz, float flDefaultVal ) const = 0;

	virtual int			ParmCount() const = 0;
	virtual int			FindParm( const char *psz ) const = 0;
	virtual const char	*GetParm( int nIndex ) const = 0;

	virtual void		SetParm( int nIndex, char const *pParm ) = 0;
};

//-----------------------------------------------------------------------------
// Purpose: Standalone command line implementation
//          Returns empty/default values for all queries since we are
//          not a command-line application.
//-----------------------------------------------------------------------------
class CStandaloneCommandLine : public ICommandLine
{
public:
	virtual void		CreateCmdLine( const char * ) {}
	virtual void		CreateCmdLine( int, char ** ) {}
	virtual const char	*GetCmdLine( void ) const { return ""; }

	virtual	const char	*CheckParm( const char *, const char ** ) const { return NULL; }
	virtual void		RemoveParm( const char * ) {}
	virtual void		AppendParm( const char *, const char * ) {}

	virtual const char	*ParmValue( const char *, const char *pDefaultVal = 0 ) const { return pDefaultVal; }
	virtual int			ParmValue( const char *, int nDefaultVal ) const { return nDefaultVal; }
	virtual float		ParmValue( const char *, float flDefaultVal ) const { return flDefaultVal; }

	virtual int			ParmCount() const { return 0; }
	virtual int			FindParm( const char * ) const { return 0; }
	virtual const char	*GetParm( int ) const { return ""; }

	virtual void		SetParm( int, char const * ) {}
};

//-----------------------------------------------------------------------------
// Singleton accessor - returns the standalone implementation
//-----------------------------------------------------------------------------
inline ICommandLine *CommandLine()
{
	static CStandaloneCommandLine s_CmdLine;
	return &s_CmdLine;
}

#endif // ICOMMANDLINE_H
