//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: POSIX ISystem implementation for standalone VGUI2.
//          Provides time, clipboard stubs, and registration.
//
// $NoKeywords: $
//=============================================================================//

#include <vgui/ISystem.h>
#include <vgui_controls/Controls.h>
#include <interface.h>
#include <sys/time.h>
#include <time.h>
#include <cstring>
#include <cstdio>

class KeyValues;

using namespace vgui2;

class CSystemPosix : public ISystem
{
public:
	CSystemPosix()
	{
		struct timeval tv;
		gettimeofday( &tv, nullptr );
		m_startTime = tv.tv_sec + tv.tv_usec / 1000000.0;
		m_frameTime = 0;
	}

	virtual void Shutdown() {}

	virtual void RunFrame()
	{
		struct timeval tv;
		gettimeofday( &tv, nullptr );
		double now = tv.tv_sec + tv.tv_usec / 1000000.0;
		m_frameTime = now - m_startTime;
	}

	virtual void ShellExecute( const char *, const char * ) {}
	virtual double GetFrameTime() { return m_frameTime; }

	virtual double GetCurrentTime()
	{
		struct timeval tv;
		gettimeofday( &tv, nullptr );
		return ( tv.tv_sec + tv.tv_usec / 1000000.0 ) - m_startTime;
	}

	virtual long GetTimeMillis()
	{
		struct timeval tv;
		gettimeofday( &tv, nullptr );
		return (long)( ( tv.tv_sec + tv.tv_usec / 1000000.0 - m_startTime ) * 1000.0 );
	}

	virtual int  GetClipboardTextCount() { return 0; }
	virtual void SetClipboardText( const char *, int ) {}
	virtual void SetClipboardText( const wchar_t *, int ) {}
	virtual int  GetClipboardText( int, char *, int ) { return 0; }
	virtual int  GetClipboardText( int, wchar_t *, int ) { return 0; }

	virtual bool SetRegistryString( const char *, const char * ) { return false; }
	virtual bool GetRegistryString( const char *, char *, int ) { return false; }
	virtual bool SetRegistryInteger( const char *, int ) { return false; }
	virtual bool GetRegistryInteger( const char *, int & ) { return false; }

	virtual KeyValues *GetUserConfigFileData( const char *, int ) { return nullptr; }
	virtual void SetUserConfigFile( const char *, const char * ) {}
	virtual void SaveUserConfigFile() {}
	virtual bool SetWatchForComputerUse( bool ) { return false; }
	virtual double GetTimeSinceLastUse() { return 0; }
	virtual int  GetAvailableDrives( char *, int ) { return 0; }
	virtual bool CommandLineParamExists( const char * ) { return false; }
	virtual const char *GetFullCommandLine() { return ""; }

	virtual bool GetCurrentTimeAndDate( int *year, int *month, int *dayOfWeek, int *day, int *hour, int *minute, int *second )
	{
		time_t t = time( nullptr );
		struct tm *tm = localtime( &t );
		if ( year ) *year = tm->tm_year + 1900;
		if ( month ) *month = tm->tm_mon + 1;
		if ( dayOfWeek ) *dayOfWeek = tm->tm_wday;
		if ( day ) *day = tm->tm_mday;
		if ( hour ) *hour = tm->tm_hour;
		if ( minute ) *minute = tm->tm_min;
		if ( second ) *second = tm->tm_sec;
		return true;
	}

	virtual double GetFreeDiskSpace( const char * ) { return 1e12; }
	virtual bool CreateShortcut( const char *, const char *, const char *, const char *, const char * ) { return false; }
	virtual bool GetShortcutTarget( const char *, char *, char *, int ) { return false; }
	virtual bool ModifyShortcutTarget( const char *, const char *, const char *, const char * ) { return false; }
	virtual bool GetCommandLineParamValue( const char *, char *, int ) { return false; }
	virtual bool DeleteRegistryKey( const char * ) { return false; }
	virtual const char *GetDesktopFolderPath() { return "/tmp"; }

private:
	double m_startTime;
	double m_frameTime;
};

static CSystemPosix g_SystemPosix;

EXPOSE_SINGLE_INTERFACE_GLOBALVAR( CSystemPosix, ISystem, VGUI_SYSTEM_INTERFACE_VERSION, g_SystemPosix );
