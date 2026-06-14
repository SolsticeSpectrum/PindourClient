//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone 2D vector.
//          Minimal implementation for VGUI2 ISurface.
//
//===========================================================================//

#ifndef VECTOR2D_H
#define VECTOR2D_H

#include "tier0/basetypes.h"
#include <math.h>

class Vector2D
{
public:
	vec_t x, y;

	Vector2D( void ) : x(0.f), y(0.f) {}
	Vector2D( vec_t X, vec_t Y ) : x(X), y(Y) {}

	vec_t operator[]( int i ) const { return ((vec_t*)this)[i]; }
	vec_t& operator[]( int i ) { return ((vec_t*)this)[i]; }

	Vector2D operator+( const Vector2D& v ) const { return Vector2D( x + v.x, y + v.y ); }
	Vector2D operator-( const Vector2D& v ) const { return Vector2D( x - v.x, y - v.y ); }
	Vector2D operator*( vec_t fl ) const { return Vector2D( x * fl, y * fl ); }

	vec_t Length() const { return sqrtf( x * x + y * y ); }
	bool IsValid() const { return isfinite(x) && isfinite(y); }

	void Init( vec_t ix = 0.f, vec_t iy = 0.f ) { x = ix; y = iy; }
};

typedef Vector2D vec2_t;

#endif // VECTOR2D_H
