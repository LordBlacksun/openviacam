/////////////////////////////////////////////////////////////////////////////
// Copyright:   (C) 2008-19 Cesar Mauri Loba - CREA Software Systems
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
#ifndef CRVCAMERA_CV_H_
#define CRVCAMERA_CV_H_

#include "crvcamera.h"
#if defined(WIN32)
#include <mutex>	// OpenViacam (upstream #10)
#endif

namespace cv {
	class VideoCapture;
}

class CCameraCV : public CCamera
{	
public:
	enum { MAX_CV_DEVICES= 10 };
	CCameraCV(int cameraId= -1, unsigned int width= 320, 
              unsigned int height= 240, float fr= 30.0f);
	virtual ~CCameraCV (void);

protected:
	virtual bool DoOpen();
	virtual void DoClose();

	virtual bool DoQueryFrame(cv::Mat& frame);

public:
#if defined(WIN32)
	// OpenViacam (upstream #10): the driver settings dialogue of DirectShow.
	// The class always offers it. ShowSettingsDialog does nothing when the
	// camera is closed.
	virtual bool HasSettingsDialog() { return true; }
	virtual void ShowSettingsDialog ();
#endif

	static int GetNumDevices();
	static char *GetDeviceName (unsigned int id);

private:
	int m_Id;
	unsigned int m_Width, m_Height;
	float m_FrameRate;
	cv::VideoCapture* m_pCvCapture;
#if defined(WIN32)
	// OpenViacam (upstream #10): DoOpen and DoClose run in the capture thread.
	// ShowSettingsDialog runs in the GUI thread. This mutex keeps them apart.
	std::mutex m_captureMutex;
#endif
	static bool g_cvInitialized;
	static int g_numDevices;
	static char g_deviceNames[MAX_CV_DEVICES][50];
};

#if defined(WIN32)
// Workround to enable capture at 30fps for some camera models
// Should be called with administrative rights
// Return 0 if ok, -1 if permission denied
int VfwCamFpsWorkaround ();
#endif

#endif
