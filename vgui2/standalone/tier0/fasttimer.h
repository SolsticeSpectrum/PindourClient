//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Standalone fast timer.
//          In the Source Engine, uses RDTSC for cycle-accurate timing.
//          Standalone: Uses clock_gettime on POSIX.
//
// $NoKeywords: $
//=============================================================================//

#ifndef FASTTIMER_H
#define FASTTIMER_H

#include "tier0/platform.h"

#ifdef POSIX
#include <time.h>
#endif

class CFastTimer
{
public:
	void Start()
	{
#ifdef POSIX
		struct timespec ts;
		clock_gettime( CLOCK_MONOTONIC, &ts );
		m_nStart = (int64)ts.tv_sec * 1000000000LL + ts.tv_nsec;
#else
		m_nStart = 0;
#endif
	}

	void End()
	{
#ifdef POSIX
		struct timespec ts;
		clock_gettime( CLOCK_MONOTONIC, &ts );
		m_nEnd = (int64)ts.tv_sec * 1000000000LL + ts.tv_nsec;
#else
		m_nEnd = 0;
#endif
	}

	int64 GetDuration() const { return m_nEnd - m_nStart; }

private:
	int64 m_nStart;
	int64 m_nEnd;
};

#endif // FASTTIMER_H
