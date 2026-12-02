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
#include "visionpipeline.h"
#include "eviacamapp.h"
#include "viacamcontroller.h"

#include "crvimage.h"
#include "timeutil.h"
#include "paths.h"
#include "simplelog.h"

#include <opencv2/imgproc/imgproc.hpp>
#include <opencv2/imgproc/imgproc_c.h>
#include <opencv2/video/tracking.hpp>
#include <opencv2/core/mat.hpp>
#include <opencv2/core/core_c.h>
#include <opencv2/video/tracking.hpp>

#include <math.h>
#include <wx/msgdlg.h>
#include <wx/stdpaths.h>
#include <wx/app.h> // OpenViacam (Q10): wxTheApp->CallAfter

// Constants
#define DEFAULT_TRACK_AREA_WIDTH_PERCENT 0.50f
#define DEFAULT_TRACK_AREA_HEIGHT_PERCENT 0.30f
#define DEFAULT_TRACK_AREA_X_CENTER_PERCENT 0.5f
#define DEFAULT_TRACK_AREA_Y_CENTER_PERCENT 0.5f
#define DEFAULT_FACE_DETECTION_TIMEOUT 5000
#define COLOR_DEGRADATION_TIME 5000

using namespace cv;

static bool safeHaarCascadeLoad(CascadeClassifier& c, const char *fileName) {
	std::string fileName0(fileName);
	bool result = false;

	try {
		result= c.load(fileName0);
	}
	catch (cv::Exception& e) {
		SLOG_WARNING("Cannot load haar cascade: %s", e.what());
	}
	catch (...) {
		SLOG_WARNING("Error loading haar cascade");
	}

	return result;
}

CVisionPipeline::CVisionPipeline (wxThreadKind kind) 
: wxThread (kind)
// Actually it is not needed all the features a condition object offers, but
// we use it because we need a timeout based wait call. The associated mutex
// is not used at all.
, m_condition(m_mutex)
, m_faceLocationStatus(0) // 0 -> not available, 1 -> available
, m_trackerFailed(false) // OpenViacam (Q10)
, m_errorRun(false) // OpenViacam (F1)
, m_errorRunStart(0) // OpenViacam (F1)
, m_lastErrorTime(0) // OpenViacam (F1)
{
	InitDefaults();

	m_isRunning= false;
	m_trackAreaTimeout.SetWaitTimeMs(COLOR_DEGRADATION_TIME);

	//
	// Load face haarcascade
	// 
	wxString cascadePath (eviacam::GetDataDir() + _T("/haarcascade_frontalface_default.xml"));
	bool result = safeHaarCascadeLoad(m_faceCascade, cascadePath.mb_str(wxConvUTF8));
	if (!result) {
		// For OpenCV 2 on linux
		result = safeHaarCascadeLoad(m_faceCascade,
			"/usr/share/opencv/haarcascades/haarcascade_frontalface_default.xml");
	}

	if (!result) {
		// For OpenCV 3	on linux
		result = safeHaarCascadeLoad(m_faceCascade,
			"/usr/share/OpenCV/haarcascades/haarcascade_frontalface_default.xml");
	}

    if (!result) {
		// For OpenCV 4	on linux
		result = safeHaarCascadeLoad(m_faceCascade,
			"/usr/share/opencv4/haarcascades/haarcascade_frontalface_default.xml");
	}
	
	if (!result) {
		wxMessageDialog dlg (NULL, _("The face localization option is not enabled."),
			_T("OpenViacam"), wxICON_ERROR | wxOK );
		dlg.ShowModal();
		return;
	}

	// Create and start face detection thread
	if (Create() == wxTHREAD_NO_ERROR) {
#if defined (WIN32)
		// On linux this ends up calling setpriority syscall which changes
		// the priority of the whole process :-( (see wxWidgets threadpsx.cpp)
		// TODO: implement it using pthreads
		SetPriority (WXTHREAD_MIN_PRIORITY);
#endif
		m_isRunning= true;
		Run();
	}
}

CVisionPipeline::~CVisionPipeline () {
	if (!m_faceCascade.empty()) {
		m_isRunning= false;
		m_condition.Signal();
		Wait();
	}
}

wxThreadError CVisionPipeline::Create(unsigned int stackSize)
{
	return wxThread::Create (stackSize);
}

// Low-priority secondary thread where face localization occurs
wxThread::ExitCode CVisionPipeline::Entry( )
{
	unsigned long ts1 = 0;
	for (;;) {
		m_condition.WaitTimeout(1000);
		if (!m_isRunning) {
			break;
		}

		unsigned long now = CTimeUtil::GetMiliCount();
		if (now - ts1>= (unsigned long) m_threadPeriod) {
			ts1 = CTimeUtil::GetMiliCount();
			// OpenViacam (Q16): look at the image and copy it under the lock.
			// The camera thread writes m_imgPrev.
			bool haveImage;
			{
				wxCriticalSectionLocker lock(m_imageCopyMutex);
				haveImage = !m_imgPrev.empty();
				if (haveImage) m_imgPrev.copyTo(m_imgThread);
			}
			if (!haveImage) continue;

			ComputeFaceTrackArea(m_imgThread);
		}
	}
	return 0;
}

void CVisionPipeline::ComputeFaceTrackArea (const cv::Mat& image)
{
	if (!m_trackFace) return;
	if (m_faceLocationStatus) return;	// Already available

	std::vector<Rect> faces;

	m_faceCascade.detectMultiScale(
		image, faces, 1.5, 2,
		cv::CASCADE_FIND_BIGGEST_OBJECT | cv::CASCADE_DO_CANNY_PRUNING,
		cv::Size(65, 65));
	
	if (faces.size()> 0) {
		// OpenViacam (Q16): the camera thread reads these values. Write them
		// under the lock.
		wxCriticalSectionLocker lock(m_imageCopyMutex);
		m_faceLocation = faces[0];
		m_faceLocationStatus = 1;

		m_waitTime.Reset();
		m_trackAreaTimeout.Reset();
	}
}

bool CVisionPipeline::IsFaceDetected () const
{
	return !m_waitTime.HasExpired();
}

static 
void DrawCorners(cv::Mat& image, const std::vector<Point2f> corners, const cv::Scalar color) {
	for (int i = 0; i < corners.size(); i++)
		cv::circle(image, corners[i], 1, color);
}

void CVisionPipeline::NewTracker(cv::Mat &image, float &xVel, float &yVel)
{
	cv::Rect2f trackArea;
	bool updateFeatures = false;

	// Face location has been updated?
	if (m_faceLocationStatus) {
		trackArea = m_faceLocation;
		m_faceLocationStatus = 0;
		updateFeatures = true;

		// OpenViacam (F1): the face thread can find a face in an old frame.
		// After the camera reopens, the new frame can be smaller. Then use the
		// track area, not this face.
		if ((m_faceLocation & cv::Rect(0, 0, image.cols, image.rows)) != m_faceLocation) {
			cv::Rect box;
			m_trackArea.GetBoxImg(image, box);
			trackArea = box;
		}
	}
	else {
		cv::Rect box;
		m_trackArea.GetBoxImg(image, box);
		trackArea = box;
				
        // Need to update corners?
		if (m_corners.size()< NUM_CORNERS) updateFeatures = true;
	}	

	if (updateFeatures) {
		// 
		// Set smaller area to extract features to track
		//
		#define SMALL_AREA_RATIO 0.4f

		cv::Rect2f featuresTrackArea;
		featuresTrackArea.x = trackArea.x + 
			trackArea.width * ((1.0f - SMALL_AREA_RATIO) / 2.0f);
		featuresTrackArea.y = trackArea.y + 
			trackArea.height * ((1.0f - SMALL_AREA_RATIO) / 2.0f);
		featuresTrackArea.width = trackArea.width * SMALL_AREA_RATIO;
		featuresTrackArea.height = trackArea.height * SMALL_AREA_RATIO;

		//
		// Find features to track
		//
		#define QUALITY_LEVEL  0.001   // 0.01
		#define MIN_DISTANTE 2

        cv::Mat prevImg = m_imgPrev(featuresTrackArea);
		
        goodFeaturesToTrack(prevImg, m_corners, NUM_CORNERS, QUALITY_LEVEL, MIN_DISTANTE);
        TermCriteria termcrit(TermCriteria::COUNT|TermCriteria::EPS,20,0.03);
        // OpenViacam: cornerSubPix throws if the image is smaller than 15 x 15
        // pixels (2 * 5 + 5). The exception ends the program.
        if (m_corners.size() && prevImg.cols >= 15 && prevImg.rows >= 15) {
		    cornerSubPix(prevImg, m_corners, Size(5, 5), Size(-1, -1), termcrit);
        }
		
		//
		// Update features location
		//
		for (int i = 0; i < m_corners.size(); i++) {
			m_corners[i].x += featuresTrackArea.x;
			m_corners[i].y += featuresTrackArea.y;
		}
	}

	// OpenViacam (upstream #50): the debug dots follow the user option too
	if (m_showTrackingMarks && slog_get_priority() >= SLOG_PRIO_DEBUG) {
	    DrawCorners(image, m_corners, cv::Scalar(255, 0, 0));
    }

	//
	// Track corners
	//
    cv::Mat prevImg = m_imgPrev(trackArea);
    cv::Mat currImg = m_imgCurr(trackArea);

	// Update corners location for the new ROI
	for (int i = 0; i < m_corners.size(); i++) {
		m_corners[i].x -= trackArea.x;
		m_corners[i].y -= trackArea.y;
	}

	vector<Point2f> new_corners;
	vector<uchar> status;
    vector<float> err;
    TermCriteria termcrit(TermCriteria::COUNT|TermCriteria::EPS,14,0.03);
    if (m_corners.size()) {
        calcOpticalFlowPyrLK(
            prevImg, currImg, m_corners, new_corners, status, err, Size(11, 11), 0, termcrit);
    }

	//
	// Accumulate motion (TODO: remove outliers?)
	//	
	int valid_corners = 0;
	float dx = 0, dy = 0;

	for (int i = 0; i< m_corners.size(); i++) {
		if (status[i] &&
			m_corners[i].x >= 0 &&
			m_corners[i].x < trackArea.width &&
			m_corners[i].y >= 0 &&
			m_corners[i].y < trackArea.height) {
			dx += m_corners[i].x - new_corners[i].x;
			dy += m_corners[i].y - new_corners[i].y;

			// Update corner location, relative to full `image`
			new_corners[i].x += trackArea.x;
			new_corners[i].y += trackArea.y;

			// Save new corner location
			m_corners[valid_corners++] = new_corners[i];
		}
	}
    m_corners.resize(valid_corners);

	if (valid_corners) {
		dx = dx / (float) valid_corners;
		dy = dy / (float) valid_corners;

		xVel = 2.0 * dx;
		yVel = 2.0 * -dy;
	}
	else {
		xVel = yVel = 0;
	}

	//
	// Update tracking area location
	//
	if (m_trackFace) {
		trackArea.x -= dx;
		trackArea.y -= dy;
	}
	
	//
	// Update visible tracking area
	//
	m_trackArea.SetSizeImg(image, cvRound(trackArea.width), cvRound(trackArea.height));
	m_trackArea.SetCenterImg(image, 
		cvRound(trackArea.x + trackArea.width / 2.0f),
		cvRound(trackArea.y + trackArea.height / 2.0f));

	//
	// Draw corners
	//
	// OpenViacam (upstream #50): draw the dots only if the user wants them
	if (m_showTrackingMarks)
		DrawCorners(image, m_corners, cv::Scalar(0, 255, 0));
}

// OpenViacam (F1): times for the recovery of the tracker after an error.
// After an error, wait ERROR_PAUSE_MS before the next try. A run of errors
// ends when no error comes for ERROR_QUIET_MS. Stop for good only when a run
// of errors continues for ERROR_GIVE_UP_MS. So a short burst of bad frames
// (for example when a camera wakes up) recovers, and a fault that does not go
// away writes about two log lines each second, then stops with the message.
enum { ERROR_PAUSE_MS = 500, ERROR_QUIET_MS = 10000, ERROR_GIVE_UP_MS = 30000 };

// OpenViacam (F1): milliseconds from 'from' to 'to'. GetMiliCount wraps at
// 2^32 ms (see timeutil.cpp), also where unsigned long has 64 bits.
static unsigned long ElapsedMs(unsigned long from, unsigned long to)
{
	return (to - from) & 0xFFFFFFFFUL;
}

bool CVisionPipeline::ProcessImage (cv::Mat& image, float& xVel, float& yVel)
{
	// OpenViacam (Q10, F1): the tracker stays stopped only after a run of
	// errors of ERROR_GIVE_UP_MS (see the catch block).
	if (m_trackerFailed) {
		xVel = yVel = 0;
		return false;
	}

	// OpenViacam (F1): a short pause after an error, before the next try.
	if (m_errorRun &&
		ElapsedMs(m_lastErrorTime, CTimeUtil::GetMiliCount()) < ERROR_PAUSE_MS) {
		xVel = yVel = 0;
		return false;
	}

	try {
		cv::cvtColor(image, m_imgCurr, cv::COLOR_BGR2GRAY);

		{
			// OpenViacam (Q16): take the lock before the first frame is copied
			// too. The locker also releases the lock when an exception occurs.
			// TODO: fine grained synchronization
			wxCriticalSectionLocker lock(m_imageCopyMutex);

			// OpenViacam (F1): the camera can reopen with a new frame size.
			// Then start again, as on the first frame. This is not an error.
			if (!m_imgPrev.empty() && m_imgPrev.size() != m_imgCurr.size()) {
				m_imgPrev.release();
				m_corners.clear();
				m_faceLocationStatus = 0;
			}

			// Initialize on first frame
			if (m_imgPrev.empty()) {
				m_imgCurr.copyTo(m_imgPrev);
			}

			NewTracker(image, xVel, yVel);

			// Store current image as previous
			cv::swap(m_imgPrev, m_imgCurr);
		}

		// Notifies face detection thread when needed
		if (m_trackFace) {
			m_trackArea.SetDegradation(255 - m_trackAreaTimeout.PercentagePassed() * 255 / 100);
			m_condition.Signal();
		}

		if (m_trackFace && m_enableWhenFaceDetected && !IsFaceDetected())
			return false;
		else
			return true;
	}
	catch (const std::exception& e) {
		// OpenViacam (Q10): before, the program ended here at once, with no
		// message, and the user lost the pointer with no warning. Now the
		// error goes to the log.
		// OpenViacam (F1): one error no longer stops the tracker for good.
		// A user with a head mouse cannot restart the program. So reset the
		// tracker state and try again after ERROR_PAUSE_MS. Only when a run
		// of errors continues for ERROR_GIVE_UP_MS (a fault that does not go
		// away), stop and show the message ONCE, on the GUI thread (because
		// this is the camera thread). A recovered error shows no message.
		SLOG_ERR("Exception: %s\n", e.what());
		xVel = yVel = 0;

		{
			// Same lock as the face thread. The lock from the try block is
			// already released here.
			wxCriticalSectionLocker lock(m_imageCopyMutex);
			m_imgPrev.release();
			m_corners.clear();
			m_faceLocationStatus = 0;
		}

		unsigned long now = CTimeUtil::GetMiliCount();
		if (!m_errorRun || ElapsedMs(m_lastErrorTime, now) >= ERROR_QUIET_MS) {
			m_errorRun = true;
			m_errorRunStart = now;
		}
		m_lastErrorTime = now;

		if (ElapsedMs(m_errorRunStart, now) >= ERROR_GIVE_UP_MS) {
			m_trackerFailed = true;
			if (wxTheApp) {
				wxTheApp->CallAfter([] {
					wxMessageBox(_("The motion tracker stopped because of an error. The pointer does not move now. Restart OpenViacam."),
						_T("OpenViacam"), wxICON_ERROR | wxOK);
				});
			}
		}
	}

	return false;
}

enum ECpuValues { LOWEST = 1500, LOW = 800, NORMAL = 400, HIGH = 100, HIGHEST = 0 };

int CVisionPipeline::GetCpuUsage ()
{
	switch (m_threadPeriod)
	{
		case LOWEST:
			return (int) CVisionPipeline::ECpuUsage(CPU_LOWEST);
			break;
		case LOW:
			return (int) CVisionPipeline::ECpuUsage(CPU_LOW);
			break;
		case HIGH:
			return (int) CVisionPipeline::ECpuUsage(CPU_HIGH);
			break;
		case HIGHEST:
			return (int) CVisionPipeline::ECpuUsage(CPU_HIGHEST);
			break;
		default:
			return (int) CVisionPipeline::ECpuUsage(CPU_NORMAL);
			break;
	}
}

void CVisionPipeline::SetCpuUsage (int value)
{
	switch (value)
	{
		case (int) CVisionPipeline::ECpuUsage(CPU_LOWEST):
			SetThreadPeriod(LOWEST);
			break;
		case (int) CVisionPipeline::ECpuUsage(CPU_LOW):
			SetThreadPeriod(LOW);
			break;
		case (int) CVisionPipeline::ECpuUsage(CPU_NORMAL):
			SetThreadPeriod(NORMAL);
			break;
		case (int) CVisionPipeline::ECpuUsage(CPU_HIGH):
			SetThreadPeriod(HIGH);
			break;
		case (int) CVisionPipeline::ECpuUsage(CPU_HIGHEST):
			SetThreadPeriod(HIGHEST);
			break;
	}
}

void CVisionPipeline::SetThreadPeriod (int value)
{
	switch (value)
	{
		case LOWEST:
			m_threadPeriod= LOWEST;
			break;
		case LOW:
			m_threadPeriod= LOW;
			break;
		case HIGH:
			m_threadPeriod= HIGH;
			break;
		case HIGHEST:
			m_threadPeriod= HIGHEST;
			break;
		default:
			m_threadPeriod= NORMAL;
			break;
	}
}

//
// Configuration methods
//
void CVisionPipeline::InitDefaults()
{
	m_trackFace= true;
	m_enableWhenFaceDetected= false;
	SetShowTrackingMarks(true);	// OpenViacam (upstream #50)
	m_waitTime.SetWaitTimeMs(DEFAULT_FACE_DETECTION_TIMEOUT);
	SetThreadPeriod(CPU_NORMAL);
	m_trackArea.SetSize (DEFAULT_TRACK_AREA_WIDTH_PERCENT, DEFAULT_TRACK_AREA_HEIGHT_PERCENT);
	m_trackArea.SetCenter (DEFAULT_TRACK_AREA_X_CENTER_PERCENT, DEFAULT_TRACK_AREA_Y_CENTER_PERCENT);
	
}

void CVisionPipeline::WriteProfileData(wxConfigBase* pConfObj)
{
	float xc, yc, width, height;

	pConfObj->SetPath (_T("motionTracker"));	

	pConfObj->Write(_T("trackFace"), m_trackFace);
	pConfObj->Write(_T("enableWhenFaceDetected"), m_enableWhenFaceDetected);
	pConfObj->Write(_T("locateFaceTimeout"), (int) m_waitTime.GetWaitTimeMs());
	pConfObj->Write(_T("threadPeriod"), (int) m_threadPeriod);
	pConfObj->Write(_T("showTrackingMarks"), m_showTrackingMarks);	// OpenViacam (upstream #50)

	m_trackArea.GetSize (width, height);
	
	pConfObj->Write (_T("trackAreaWidth"), (double) width);
	pConfObj->Write (_T("trackAreaHeight"), (double) height);

	if (!m_trackFace) {		
		m_trackArea.GetCenter (xc, yc);
		pConfObj->Write (_T("trackAreaCenterX"), (double) xc);
		pConfObj->Write (_T("trackAreaCenterY"), (double) yc);
	}

	pConfObj->SetPath (_T(".."));
}

void CVisionPipeline::ReadProfileData(wxConfigBase* pConfObj)
{
	// Ensure proper default values if read fails
	double	xc= DEFAULT_TRACK_AREA_X_CENTER_PERCENT, 
		yc= DEFAULT_TRACK_AREA_Y_CENTER_PERCENT,
                width= DEFAULT_TRACK_AREA_WIDTH_PERCENT,
		height= DEFAULT_TRACK_AREA_HEIGHT_PERCENT;
				
	int locateFaceTimeout = DEFAULT_FACE_DETECTION_TIMEOUT;
	int threadPeriod = -1;
	bool showTrackingMarks = true;	// OpenViacam (upstream #50)

	pConfObj->SetPath (_T("motionTracker"));
	pConfObj->Read(_T("trackFace"), &m_trackFace);
	pConfObj->Read(_T("enableWhenFaceDetected"), &m_enableWhenFaceDetected);
	pConfObj->Read(_T("locateFaceTimeout"), &locateFaceTimeout);
	pConfObj->Read (_T("trackAreaWidth"), &width);
	pConfObj->Read (_T("trackAreaHeight"), &height);
	pConfObj->Read (_T("threadPeriod"), &threadPeriod);
	pConfObj->Read (_T("showTrackingMarks"), &showTrackingMarks);	// OpenViacam (upstream #50)

	SetThreadPeriod(threadPeriod);
	SetShowTrackingMarks(showTrackingMarks);

	// OpenViacam (Q17): a negative value became a very long wait. Use the
	// default value.
	if (locateFaceTimeout < 0) locateFaceTimeout = DEFAULT_FACE_DETECTION_TIMEOUT;

	m_trackArea.SetSize ((float) width, (float)height);
	m_waitTime.SetWaitTimeMs(locateFaceTimeout);

	if (!m_trackFace) {
		pConfObj->Read (_T("trackAreaCenterX"), &xc);
		pConfObj->Read (_T("trackAreaCenterY"), &yc);

		m_trackArea.SetCenter ((float)xc, (float)yc);		
	}

	pConfObj->SetPath (_T(".."));
}
