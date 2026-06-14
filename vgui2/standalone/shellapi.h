#ifndef SHELLAPI_H_STUB
#define SHELLAPI_H_STUB
// Standalone POSIX: shellapi.h is Windows-specific
// ShellExecute used by FileOpenDialog
inline void ShellExecuteA(void*, const char*, const char*, const char*, const char*, int) {}
#define ShellExecute ShellExecuteA
#define SW_SHOWNORMAL 1
#endif
