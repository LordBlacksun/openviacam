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
#include "crvcamera_cv.h"
#include <opencv2/core/mat.hpp>
#include <opencv2/videoio.hpp>
#include <sys/timeb.h>
#include <sys/types.h>
#include <stdio.h>
#include <cassert>
#if defined(WIN32)
// OpenViacam (A6). Before <windows.h>: its min and max macros break the
// OpenCV headers that crvcamera_wdm.h includes.
#include "crvcamera_wdm.h"
#endif

bool CCameraCV::g_cvInitialized= false;
int CCameraCV::g_numDevices= 0;
char CCameraCV::g_deviceNames[MAX_CV_DEVICES][50];

#if defined(WIN32)
#include <windows.h>

#define MAX_KEY_LENGTH 255
#define MAX_VALUE_NAME 16383

// Workround to enable capture at 30fps for some camera models
// Should be called with administrative rights
// Return 0 if ok, -1 if permission denied
int VfwCamFpsWorkaround ()
{
	HKEY hKey;    
	TCHAR    achKey[MAX_KEY_LENGTH];   // buffer for subkey name
    DWORD    cbName;                   // size of name string 
    TCHAR    achClass[MAX_PATH] = TEXT("");  // buffer for class name 
    DWORD    cchClassName = MAX_PATH;  // size of class string 
    DWORD    cSubKeys=0;               // number of subkeys 
    DWORD    cbMaxSubKey;              // longest subkey size 
    DWORD    cchMaxClass;              // longest class string 
    DWORD    cValues;              // number of values for key 
    DWORD    cchMaxValue;          // longest value name 
    DWORD    cbMaxValueData;       // longest value data 
    DWORD    cbSecurityDescriptor; // size of security descriptor 
    FILETIME ftLastWriteTime;      // last write time 
	DWORD i, retCode;   
   // DWORD cchValue = MAX_VALUE_NAME; 

	// Open key
	retCode= RegOpenKeyEx(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Microsoft\\VfWWDM Mapper"), 
							0, KEY_ALL_ACCESS, &hKey);
	if (retCode!= ERROR_SUCCESS) return -1;

	// Get the class name and the value count. 
    retCode = RegQueryInfoKey(
        hKey,                    // key handle 
        achClass,                // buffer for class name 
        &cchClassName,           // size of class string 
        NULL,                    // reserved 
        &cSubKeys,               // number of subkeys 
        &cbMaxSubKey,            // longest subkey size 
        &cchMaxClass,            // longest class string 
        &cValues,                // number of values for this key 
        &cchMaxValue,            // longest value name 
        &cbMaxValueData,         // longest value data 
        &cbSecurityDescriptor,   // security descriptor 
        &ftLastWriteTime);       // last write time 
 
	// Enumerate the subkeys
	if (cSubKeys) {
		for (i=0; i<cSubKeys; i++) { 
			cbName = MAX_KEY_LENGTH;
			retCode = RegEnumKeyEx(hKey, i,	achKey, &cbName, NULL, 
									NULL, NULL, &ftLastWriteTime); 

			if (retCode == ERROR_SUCCESS) {
				HKEY hKeyValue;

				retCode= RegOpenKeyEx(hKey, achKey, 0, KEY_WRITE, &hKeyValue);
				if (retCode== ERROR_SUCCESS) {
					DWORD value= 333330;
					retCode= RegSetValueEx(hKeyValue, TEXT("AvgTimePerFrame"), 0, REG_DWORD,
											(const BYTE *) &value, sizeof(DWORD));
					// OpenViacam: close the key only if it was opened.
					// hKeyValue has no value when RegOpenKeyEx fails.
					RegCloseKey(hKeyValue);
				}
			}
		}
	} 

	// Close key
	RegCloseKey(hKey);

	return 0;
}

#endif

CCameraCV::CCameraCV(int cameraId, unsigned int width, int unsigned height, float fr)
{
	if (cameraId>= GetNumDevices()) throw camera_exception("wrong camera id");
	m_Id= cameraId;
	m_Width= width;
	m_Height= height;
	m_FrameRate= fr;
	m_pCvCapture = new cv::VideoCapture();

	// OpenViacam (Q15): the program does not call VfwCamFpsWorkaround now. It
	// wrote a value under HKEY_LOCAL_MACHINE at each start. A user program must
	// not change machine settings, and without administrator rights the write
	// failed. The function stays, but nothing calls it.
}

CCameraCV::~CCameraCV(void)
{
	Close ();	
	delete m_pCvCapture;
	m_pCvCapture = nullptr;
}

bool CCameraCV::DoOpen ()
{
#if defined(WIN32)
	// OpenViacam (upstream #10): see m_captureMutex.
	std::lock_guard<std::mutex> lock (m_captureMutex);
#endif
	if (m_pCvCapture->isOpened()) return true;	// Already opened
#if defined(WIN32)
	// OpenViacam (A6): open with DirectShow. The camera list (CCameraWDM)
	// comes from DirectShow, so the same number gives the same camera.
	// DirectShow also has virtual cameras (for example OBS). The default
	// backend (Media Foundation) has a different order and no such cameras.
	// OpenViacam (review before R1): OpenCV opens a camera by its position
	// among all entries of the DirectShow list (see
	// videoInput::getDeviceRawIndex). With this number it opens the correct
	// camera or none, never another camera.
	m_pCvCapture->open(CCameraWDM::GetDeviceRawIndex(m_Id), cv::CAP_DSHOW);
#else
	m_pCvCapture->open(m_Id);
#endif
	if (!m_pCvCapture->isOpened()) return false;
	
	// Try to set capture parameters although not always works
	m_pCvCapture->set(cv::CAP_PROP_FRAME_WIDTH, static_cast<double>(m_Width));
	m_pCvCapture->set(cv::CAP_PROP_FRAME_HEIGHT, static_cast<double>(m_Height));
	// The following line does nothing under MS Windows
	//m_pCvCapture->set(cv::CAP_PROP_FPS, static_cast<double>(m_FrameRate));

	return true;
}

void CCameraCV::DoClose ()
{
#if defined(WIN32)
	// OpenViacam (upstream #10): see m_captureMutex.
	std::lock_guard<std::mutex> lock (m_captureMutex);
#endif
	m_pCvCapture->release();
}

#if defined(WIN32)
// OpenViacam (upstream #10): open the property page of the camera driver.
// OpenCV (DirectShow) opens the page in its own thread and returns at once.
// If the capture thread opens or closes the camera at this time, do nothing.
void CCameraCV::ShowSettingsDialog ()
{
	std::unique_lock<std::mutex> lock (m_captureMutex, std::try_to_lock);
	if (!lock.owns_lock()) return;
	if (!m_pCvCapture->isOpened()) return;
	m_pCvCapture->set(cv::CAP_PROP_SETTINGS, 1);
}
#endif

bool CCameraCV::DoQueryFrame(cv::Mat& frame)
{
	assert (m_pCvCapture->isOpened());
	if (!m_pCvCapture->isOpened()) return false; // FIXME(silhusk): could remove this check?

	if (!m_pCvCapture->read(frame)) {
		return false;
	};
	
#if defined(linux)
	// FIXME(silhusk): reimplement for `frame` instead of `pImage`
	// It seems that under Linux no proper channelSeq is reported
	// Tested with Logitech Quickcam pro 4000 
	pImage->channelSeq[0]= 'B';
	pImage->channelSeq[2]= 'R';
#endif

	return true;
}

int CCameraCV::GetNumDevices()
{
	if (!g_cvInitialized) {		
		g_cvInitialized= true; 

#if defined(WIN32)
		// OpenViacam (A6): count the cameras from the DirectShow list. The
		// old code opened each camera in turn and stopped at the first one
		// that did not open (for example, one in use by another program), so
		// the cameras after it were not in the list.
		int n= CCameraWDM::GetNumDevices();
		if (n> MAX_CV_DEVICES) n= MAX_CV_DEVICES;
		for (int i= 0; i< n; ++i)
			snprintf (g_deviceNames[i], sizeof(g_deviceNames[i]), "Camera (Id:%d)", i);
		g_numDevices= n;
#else
		int i;
		cv::VideoCapture tmpCapture;

		// Detect number of connected devices
		for (i= 0; i< MAX_CV_DEVICES; ++i) {
			if (!tmpCapture.open(i)) break;

			tmpCapture.release();

			// Generate device name
			sprintf (g_deviceNames[i], "Camera (Id:%d)", i);
		}		
		g_numDevices= i;
#endif
	}
	return g_numDevices;
}

char* CCameraCV::GetDeviceName (unsigned int id)
{
	if ((int) id>= GetNumDevices()) return NULL;	
	return g_deviceNames[id];
}
