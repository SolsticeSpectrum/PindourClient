//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: SAL annotations for static analysis.
//          Standalone: Empty. These are only used by MSVC /analyze.
//
// $NoKeywords: $
//=============================================================================//

#ifndef ANNOTATIONS_H
#define ANNOTATIONS_H

// SAL annotations are MSVC-specific static analysis hints
// Standalone: All expand to nothing
#define ANALYZE_SUPPRESS( wnum )
#define ANALYZE_SUPPRESS2( wnum1, wnum2 )

// Source Annotation Language macros used throughout Valve code
#ifndef OUT_Z_ARRAY
#define OUT_Z_ARRAY
#endif
#ifndef OUT_Z_CAP
#define OUT_Z_CAP( x )
#endif
#ifndef OUT_CAP_C
#define OUT_CAP_C( x )
#endif
#ifndef OUT_Z_BYTECAP
#define OUT_Z_BYTECAP( x )
#endif
#ifndef IN_Z
#define IN_Z
#endif
#ifndef INOUT_Z_CAP
#define INOUT_Z_CAP( x )
#endif
#ifndef INOUT_Z_ARRAY
#define INOUT_Z_ARRAY
#endif
#ifndef OUT_Z
#define OUT_Z
#endif
#ifndef INOUT_Z_BYTECAP
#define INOUT_Z_BYTECAP( x )
#endif
#ifndef OUT_CAP
#define OUT_CAP( x )
#endif
#ifndef OUT_BYTECAP
#define OUT_BYTECAP( x )
#endif

#endif // ANNOTATIONS_H
