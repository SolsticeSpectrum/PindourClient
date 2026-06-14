//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone 3D vector.
//          Minimal implementation for VGUI2.
//
//===========================================================================//

#ifndef VECTOR_H
#define VECTOR_H

#include "tier0/basetypes.h"
#include <math.h>

class Vector
{
public:
	vec_t x, y, z;

	Vector( void ) : x(0.f), y(0.f), z(0.f) {}
	Vector( vec_t X, vec_t Y, vec_t Z ) : x(X), y(Y), z(Z) {}

	vec_t operator[]( int i ) const { return ((vec_t*)this)[i]; }
	vec_t& operator[]( int i ) { return ((vec_t*)this)[i]; }

	Vector operator+( const Vector& v ) const { return Vector( x + v.x, y + v.y, z + v.z ); }
	Vector operator-( const Vector& v ) const { return Vector( x - v.x, y - v.y, z - v.z ); }
	Vector operator*( vec_t fl ) const { return Vector( x * fl, y * fl, z * fl ); }
	Vector &operator*=( vec_t fl ) { x *= fl; y *= fl; z *= fl; return *this; }
	Vector &operator+=( const Vector& v ) { x += v.x; y += v.y; z += v.z; return *this; }
	Vector &operator-=( const Vector& v ) { x -= v.x; y -= v.y; z -= v.z; return *this; }
	bool operator==( const Vector& v ) const { return x == v.x && y == v.y && z == v.z; }
	bool operator!=( const Vector& v ) const { return !(*this == v); }

	vec_t Length() const { return sqrtf( x * x + y * y + z * z ); }
	bool IsValid() const { return isfinite(x) && isfinite(y) && isfinite(z); }

	void Init( vec_t ix = 0.f, vec_t iy = 0.f, vec_t iz = 0.f ) { x = ix; y = iy; z = iz; }
};

typedef Vector QAngle;
typedef Vector Quaternion;
typedef Vector RadianEuler;

// vec_t helpers
inline vec_t VectorLength( const Vector& v ) { return v.Length(); }

#endif // VECTOR_H
