//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone IFileSystem implementation using stdio.
//
// $NoKeywords: $
//=============================================================================//

#include "filesystem.h"
#include <interface.h>
#include <cstdio>
#include <cstring>
#include <sys/stat.h>

class CStdFileSystem : public IFileSystem
{
public:
	virtual void Mount() {}
	virtual void Unmount() {}
	virtual void RemoveAllSearchPaths() {}
	virtual void AddSearchPath( const char *, const char * ) {}
	virtual bool RemoveSearchPath( const char * ) { return false; }
	virtual void RemoveFile( const char *, const char * ) {}
	virtual void CreateDirHierarchy( const char *, const char * ) {}

	virtual bool FileExists( const char *pFileName )
	{
		struct stat st;
		return stat( pFileName, &st ) == 0;
	}

	virtual bool IsDirectory( const char *pFileName )
	{
		struct stat st;
		if ( stat( pFileName, &st ) != 0 ) return false;
		return S_ISDIR( st.st_mode );
	}

	virtual FileHandle_t Open( const char *pFileName, const char *pOptions, const char * )
	{
		return (FileHandle_t)fopen( pFileName, pOptions );
	}

	virtual void Close( FileHandle_t file )
	{
		if ( file ) fclose( (FILE *)file );
	}

	virtual void Seek( FileHandle_t file, int pos, FileSystemSeek_t seekType )
	{
		int whence = SEEK_SET;
		if ( seekType == FILESYSTEM_SEEK_CURRENT ) whence = SEEK_CUR;
		else if ( seekType == FILESYSTEM_SEEK_TAIL ) whence = SEEK_END;
		fseek( (FILE *)file, pos, whence );
	}

	virtual unsigned Tell( FileHandle_t file ) { return (unsigned)ftell( (FILE *)file ); }

	virtual unsigned Size( FileHandle_t file )
	{
		FILE *f = (FILE *)file;
		long pos = ftell( f );
		fseek( f, 0, SEEK_END );
		unsigned sz = (unsigned)ftell( f );
		fseek( f, pos, SEEK_SET );
		return sz;
	}

	virtual unsigned Size( const char *pFileName )
	{
		struct stat st;
		if ( stat( pFileName, &st ) != 0 ) return 0;
		return (unsigned)st.st_size;
	}

	virtual long GetFileTime( const char * ) { return 0; }
	virtual void FileTimeToString( char *pStrip, int, long ) { if ( pStrip ) pStrip[0] = 0; }

	virtual bool IsOk( FileHandle_t file ) { return file && !feof( (FILE *)file ); }
	virtual void Flush( FileHandle_t file ) { if ( file ) fflush( (FILE *)file ); }
	virtual bool EndOfFile( FileHandle_t file ) { return !file || feof( (FILE *)file ); }

	virtual int Read( void *pOutput, int size, FileHandle_t file )
	{
		return (int)fread( pOutput, 1, size, (FILE *)file );
	}

	virtual int Write( void const *pInput, int size, FileHandle_t file )
	{
		return (int)fwrite( pInput, 1, size, (FILE *)file );
	}

	virtual char *ReadLine( char *pOutput, int maxChars, FileHandle_t file )
	{
		return fgets( pOutput, maxChars, (FILE *)file );
	}

	virtual int FPrintf( FileHandle_t file, char *pFormat, ... )
	{
		va_list args;
		va_start( args, pFormat );
		int ret = vfprintf( (FILE *)file, pFormat, args );
		va_end( args );
		return ret;
	}

	virtual char *GetReadBuffer( FileHandle_t, char *pBuffer ) { return pBuffer; }
	virtual void ReleaseReadBuffer( FileHandle_t, char * ) {}
	virtual const char *FindFirst( const char *, FileFindHandle_t *, const char * ) { return nullptr; }
	virtual const char *FindNext( FileFindHandle_t ) { return nullptr; }
	virtual bool FindIsDirectory( FileFindHandle_t ) { return false; }
	virtual void FindClose( FileFindHandle_t ) {}
	virtual void GetLocalCopy( const char * ) {}
	virtual const char *GetLocalPath( const char *pFileName, char *pLocalPath, int maxlen )
	{
		strncpy( pLocalPath, pFileName, maxlen );
		return pLocalPath;
	}
	virtual char *ParseFile( char *data, char *token, bool *wasquoted )
	{
		return ::ParseFile( data, token, wasquoted );
	}
	virtual bool FullPathToRelativePath( const char *, char * ) { return false; }
	virtual bool GetCurrentDirectory( char *pDirectory, int maxlen )
	{
		return getcwd( pDirectory, maxlen ) != nullptr;
	}
	virtual void PrintOpenedFiles() {}
	virtual void SetWarningFunc( void (*)( const char *, ... ) ) {}
	virtual void SetWarningLevel( FileWarningLevel_t ) {}
	virtual void LogLevelLoadStarted( const char * ) {}
	virtual void LogLevelLoadFinished( const char * ) {}
	virtual int  HintResourceNeed( const char *, int ) { return 0; }
	virtual int  PauseResourcePreloading() { return 0; }
	virtual int  ResumeResourcePreloading() { return 0; }
	virtual int  SetVBuf( FileHandle_t, char *, int, long ) { return 0; }
	virtual void GetInterfaceVersion( char *p, int maxlen ) { strncpy( p, "009", maxlen ); }
	virtual bool IsFileImmediatelyAvailable( const char * ) { return true; }
	virtual void *WaitForResources( const char * ) { return nullptr; }
	virtual bool GetWaitForResourcesProgress( WaitForResourcesHandle_t, float *, bool * ) { return false; }
	virtual void CancelWaitForResources( WaitForResourcesHandle_t ) {}
	virtual bool IsAppReadyForOfflinePlay() { return true; }
	virtual void AddPackFile( const char *, const char * ) {}
	virtual void *OpenFromCacheForRead( const char *, const char *, const char * ) { return nullptr; }
};

static CStdFileSystem g_StdFileSystem;

EXPOSE_SINGLE_INTERFACE_GLOBALVAR( CStdFileSystem, IFileSystem, FILESYSTEM_INTERFACE_VERSION, g_StdFileSystem );

// Also expose as the global pointer
extern IBaseFileSystem *g_pFullFileSystem;

// This is called early to set up the global
static struct FileSystemInit {
	FileSystemInit() { g_pFullFileSystem = (IBaseFileSystem *)&g_StdFileSystem; }
} s_fsInit;
