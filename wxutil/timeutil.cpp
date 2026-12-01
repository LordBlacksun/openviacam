/////////////////////////////////////////////////////////////////////////////
// Name:        timeutil.cpp
// Purpose:  
// Author:      Cesar Mauri Loba (cesar at crea-si dot com)
// Modified by: 
// Created:     
// Copyright:   (C) 2008 - 2010 Cesar Mauri Loba - CREA Software Systems
// 
//  This program is free software: you can redistribute it and/or modify
//  it under the terms of the GNU General Public License as published by
//  the Free Software Foundation, either version 3 of the License, or
//  (at your option) any later version.
//
//  This program is distributed in the hope that it will be useful,
//  but WITHOUT ANY WARRANTY; without even the implied warranty of
//  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//  GNU General Public License for more details.
//
//  You should have received a copy of the GNU General Public License
//  along with this program.  If not, see <http://www.gnu.org/licenses/>.
/////////////////////////////////////////////////////////////////////////////
#include "timeutil.h"

#if defined(WIN32)
// Windows
#include <windows.h>
#else
// Linux
#include <stdlib.h>
#include <sys/time.h>
#endif

unsigned long CTimeUtil::GetMiliCount()
{
#if defined(WIN32)
	// Windows
	return GetTickCount();
#else
	// Linux
	struct timeval tv;
	//struct timezone tz;
	gettimeofday(&tv, NULL); //&tz);

	// OpenViacam (Q47): the seconds are multiplied by 1000, not by 1000000.
	// Where unsigned long has 32 bits (for example a 32-bit Linux), the old
	// product wrapped every 71 minutes, then divided by 1000, so the count
	// jumped back and a running wait time ended at once. Now the count wraps
	// only at 2^32 ms, as GetTickCount does on Windows, and the wait time
	// code (unsigned subtraction) handles that. The result is the same on 64 bits.
	return ((unsigned long) tv.tv_sec * 1000UL + (unsigned long) tv.tv_usec / 1000UL);
#endif	
}
