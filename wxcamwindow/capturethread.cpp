/////////////////////////////////////////////////////////////////////////////
// Name:        capturethread.cpp
// Purpose:		
// Author:      Cesar Mauri Loba (cesar at crea-si dot com)
// Modified by: 
// Created:     
// Copyright:   (C) 2008 Cesar Mauri Loba - CREA Software Systems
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

#ifdef __GNUG__
#pragma implementation
#pragma interface
#endif

#ifndef  WX_PRECOMP
  #include "wx/wx.h"
#endif //precompiled headers

#include <opencv2/opencv.hpp>
#include <chrono>	// OpenViacam (F1): timers for the camera recovery

#include "capturethread.h"
#include "crvcamera.h"
#include "camwindow.h"
#include "simplelog.h"	// OpenViacam (F1)

// OpenViacam (F1): times for the recovery of a lost camera, in milliseconds.
// When no frame arrives for CAMERA_LOST_MS, the thread closes the camera and
// opens it again. A camera that was just opened gets FIRST_FRAME_MS for its
// first frame, because some cameras start slowly. When the camera does not
// open, the thread tries again after each REOPEN_INTERVAL_MS.
static const long long CAMERA_LOST_MS = 2000;
static const long long FIRST_FRAME_MS = 5000;
static const long long REOPEN_INTERVAL_MS = 2000;

// OpenViacam (F1): the milliseconds from "since" until now. The steady clock
// does not change when the system clock changes (for example after sleep).
static long long ElapsedMs (std::chrono::steady_clock::time_point since)
{
	return std::chrono::duration_cast<std::chrono::milliseconds>(
		std::chrono::steady_clock::now() - since).count();
}

// Constructor
CCaptureThread::CCaptureThread (CCamera *pCamera, CCamWindow *pCamWindow, 
						CProcessImage *pProcessImage, wxThreadKind kind) : wxThread (kind)
{
	assert (pCamera!= NULL);
	m_pCamera= pCamera;
	m_pCamWindow= pCamWindow;
	m_pProcessImage= pProcessImage;
	m_Life = true;
}

// Destructor
CCaptureThread::~CCaptureThread ()
{
}

wxThreadError CCaptureThread::Create(unsigned int stackSize)
{
	if (m_pCamera== NULL) return wxTHREAD_NO_RESOURCE;
	//if (!m_pCamera->Open()) return wxTHREAD_NO_RESOURCE;

	return wxThread::Create (stackSize);
}

wxThread::ExitCode CCaptureThread::Entry( )
{
	typedef std::chrono::steady_clock Clock;	// OpenViacam (F1)

	// Camera shold be opened inside calling thread
	// OpenViacam (F1): when the camera does not open, do not stop the program.
	// The old code showed a message box from this thread (this is not safe in
	// wxWidgets) and called exit(0). Now the loop below tries again to open
	// the camera, until it opens or the thread stops.
	bool cameraOpen = m_pCamera->Open();
	if (!cameraOpen)
		SLOG_ERR("Cannot open the camera. Try again every %d ms.", (int) REOPEN_INTERVAL_MS);

	// OpenViacam (F1): the state of the camera recovery.
	// lastOpenTry: the time of the last call to Open().
	// lastFrameTime: the time of the last good frame, or of the last Open().
	// frameSinceOpen: true when a good frame arrived after the last Open().
	// recovering: true from a failure until the next good frame (for the log).
	Clock::time_point lastOpenTry = Clock::now();
	Clock::time_point lastFrameTime = lastOpenTry;
	bool frameSinceOpen = false;
	bool recovering = !cameraOpen;

	// Start thread main loop
	cv::Mat frame;
	while (m_Life)
	{
		if (TestDestroy()) break;

		// OpenViacam (F1): when the camera is closed, try to open it after each
		// REOPEN_INTERVAL_MS. Between the tries, wait 20 ms at a time. Thus
		// Finish() stops the thread quickly also in this state.
		if (!cameraOpen) {
			if (ElapsedMs(lastOpenTry) >= REOPEN_INTERVAL_MS) {
				cameraOpen = m_pCamera->Open();
				lastOpenTry = Clock::now();
				if (cameraOpen) {
					lastFrameTime = lastOpenTry;
					frameSinceOpen = false;
				}
			}
			if (!cameraOpen) {
				wxMilliSleep(20);
				continue;
			}
		}

		// OpenViacam (Q11): also use the result of QueryFrame. When the camera is
		// not open, QueryFrame returns false and keeps the old frame. Then the
		// loop used the old frame again with no pause.
		bool gotFrame = m_pCamera->QueryFrame(frame);

		if (!gotFrame || frame.empty()) {
			wxMilliSleep(20); // If no result wait some time to avoid consuming all CPU

			// OpenViacam (F1): when no frame arrives for some time, the camera
			// is possibly lost (USB cable removed, driver reset, sleep and
			// wake). The old code tried to read the camera forever, and the
			// pointer did not move again. Now close the camera, and open it
			// again at the next loop. If it does not open, the code above
			// tries again after each REOPEN_INTERVAL_MS.
			const long long limit = frameSinceOpen ? CAMERA_LOST_MS : FIRST_FRAME_MS;
			if (ElapsedMs(lastFrameTime) >= limit) {
				if (!recovering)
					SLOG_WARNING("No frames from the camera for %d ms. Close the camera and open it again.", (int) limit);
				recovering = true;
				m_pCamera->Close();
				cameraOpen = false;
				// Make the next loop try to open the camera at once.
				lastOpenTry = Clock::now() - std::chrono::milliseconds(REOPEN_INTERVAL_MS);
			}
		}
		else {
			// OpenViacam (F1): a good frame. Keep its time for the recovery.
			if (recovering) {
				SLOG_INFO("The camera gives frames again.");
				recovering = false;
			}
			lastFrameTime = Clock::now();
			frameSinceOpen = true;

			if (m_pProcessImage) m_pProcessImage->ProcessImage (frame);
			if (m_pCamWindow) m_pCamWindow->DrawCam (frame);
		}
	}

	m_pCamera->Close();
	
	return NULL;
}
