/////////////////////////////////////////////////////////////////////////////
// Name:        checkupdates.cpp
// Purpose:     
// Author:      Cesar Mauri Loba (cesar at crea-si dot com)
// Copyright:   (C) 2012-14 Cesar Mauri Loba - CREA Software Systems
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

#include "checkupdates.h"
#include "config.h"

#include <wx/intl.h>
#include <wx/thread.h>
#include <wx/webrequest.h>

#include <cctype>
#include <string>

// OpenViacam (decision D10): the update check uses HTTPS only. It asks the
// GitHub Releases API for the newest release of this repository. The operating
// system checks the server certificate (WinHTTP on Windows). Never call
// DisablePeerVerify() on this request. The check only reads a version number.
// It does not download or run anything.
#define UPDATE_HOSTNAME "api.github.com"
#define UPDATE_URL "https://api.github.com/repos/LordBlacksun/openviacam/releases/latest"



// Compare two version strings
// Return:
// -1: s1< s2
// 0: s1== s2
// 1: s1> s2
static
int versionstrcmp(const char* s1, const char* s2)
{
	int compo_s1[4], compo_s2[4];

	for (int i= 0; i< 4; i++) compo_s1[i]= compo_s2[i]= 0;

	sscanf (s1, "%d.%d.%d.%d", &compo_s1[0], &compo_s1[1], &compo_s1[2], &compo_s1[3]);
	sscanf (s2, "%d.%d.%d.%d", &compo_s2[0], &compo_s2[1], &compo_s2[2], &compo_s2[3]);

	for (int i= 0; i< 4; i++) {
		if (compo_s1[i]< compo_s2[i]) return -1;
		if (compo_s1[i]> compo_s2[i]) return 1;
	}

	return 0;
}

#define VERSION_STRING_MAX_SIZE	20

// OpenViacam: get the version from the "tag_name" field of the GitHub answer.
// For example, "v2.2.0" gives "2.2.0". Return false if the field is missing,
// or if the value is empty, too long, or has characters other than digits and
// dots. A value that is not correct is never used.
static
bool parse_tag_name(const std::string& json, std::string* version)
{
	const std::string key("\"tag_name\"");
	std::string::size_type pos = json.find(key);
	if (pos == std::string::npos) return false;
	pos += key.size();
	// Skip spaces, then expect ':'
	while (pos < json.size() && isspace(static_cast<unsigned char>(json[pos]))) pos++;
	if (pos >= json.size() || json[pos] != ':') return false;
	pos++;
	// Skip spaces, then expect the opening quote
	while (pos < json.size() && isspace(static_cast<unsigned char>(json[pos]))) pos++;
	if (pos >= json.size() || json[pos] != '"') return false;
	pos++;
	const std::string::size_type end = json.find('"', pos);
	if (end == std::string::npos) return false;

	std::string tag = json.substr(pos, end - pos);
	if (!tag.empty() && (tag[0] == 'v' || tag[0] == 'V')) tag.erase(0, 1);
	if (tag.empty() || tag.size() > VERSION_STRING_MAX_SIZE) return false;
	if (tag[0] < '0' || tag[0] > '9') return false;
	for (std::string::size_type i = 0; i < tag.size(); i++) {
		const char c = tag[i];
		if (!((c >= '0' && c <= '9') || c == '.')) return false;
	}

	if (version) (*version) = tag;
	return true;
}

// Check if a new version of the software is available.
// OpenViacam: this function now asks UPDATE_URL over HTTPS (see above).
// It runs in a worker thread, so it uses a synchronous request.
//
// Return:
//  1: newer version available
//  0: no newer version available (also when no release exists yet)
//	-1: local version newer than remote!
//	-3: cannot connect to host (this includes a certificate error)
//  -5: generic error (wrong answer from the server)

#if !wxCHECK_VERSION(3, 3, 0)
// OpenViacam (A8): wxWebRequestSync is new in wxWidgets 3.3. Some Linux
// systems have wxWidgets 3.2. There, the update check cannot be in the build
// (the Autotools build has it off by default). Nothing calls this function
// when ENABLE_UPDATES_CHECK is not defined.
#if defined(ENABLE_UPDATES_CHECK)
#error "The update check needs wxWidgets 3.3 or later. Configure without --enable-updates-check (it is off by default)."
#endif
static
int check_updates(std::string* new_version)
{
	(void) new_version;
	return -5;
}
#else
static
int check_updates(std::string* new_version)
{
	wxWebRequestSync request =
		wxWebSessionSync::GetDefault().CreateRequest(wxT(UPDATE_URL));
	if (!request.IsOk()) return -5;

	request.SetHeader(wxT("Accept"), wxT("application/vnd.github+json"));
	request.SetHeader(wxT("X-GitHub-Api-Version"), wxT("2022-11-28"));
	// GitHub requires a User-Agent. It names only the program and its version.
	request.SetHeader(wxT("User-Agent"), wxT("OpenViacam/") wxT(VERSION));
	request.SetTimeouts(10000, 10000); // 10 seconds

	const wxWebRequestBase::Result result = request.Execute();

	// wxWidgets also sets State_Failed when the server answers with a status of
	// 400 or more (GetResultFromHTTPStatus in its webrequest.cpp). So look at
	// the answer first: when the server answered, its status decides. Only no
	// answer at all is a connection failure.
	const wxWebResponse response = request.GetResponse();
	const int status = response.IsOk() ? response.GetStatus() : 0;

	// 404: the repository has no release yet. This is not an error.
	if (status == 404) {
		if (new_version) (*new_version) = VERSION;
		return 0;
	}
	if (result.state == wxWebRequestBase::State_Failed && status == 0) return -3;
	if (result.state != wxWebRequestBase::State_Completed) return -5;
	if (status != 200) return -5;

	// A release answer is a few kilobytes. Refuse a very large answer.
	if (response.GetContentLength() > 1024 * 1024) return -5;

	std::string version;
	const wxString body = response.AsString();
	if (!parse_tag_name(std::string(body.utf8_str()), &version)) return -5;

	if (new_version) (*new_version) = version;
	return versionstrcmp(version.c_str(), VERSION);
}
#endif // wxCHECK_VERSION(3, 3, 0)

DECLARE_EVENT_TYPE(THREAD_FINISHED_EVENT, wxCommandEvent);

DEFINE_EVENT_TYPE(THREAD_FINISHED_EVENT);
DEFINE_EVENT_TYPE(CHECKUPDATE_FINISHED_EVENT);

BEGIN_EVENT_TABLE(eviacam::CheckUpdates, wxEvtHandler)
	EVT_COMMAND(wxID_ANY, THREAD_FINISHED_EVENT, eviacam::CheckUpdates::OnThreadFinished)
END_EVENT_TABLE()

namespace eviacam {

void CheckUpdates::OnThreadFinished(wxCommandEvent& event)
{
	// This event handler translates the event sent from the worker thread,
	// which stores version name using a SetClientData, into a new wxCommandEvent
	// which uses SetString. We need to do so in order to maintain compatibility with
	// wx2.x. There are chances to leak some memory if some THREAD_FINISHED_EVENT are
	// discarded and thus not properly deallocated. 
	// TODO: when wx 3.0 takes over 2.x remove this stuff and send events directly 
	// from the thread using wxQueueEvent. See here for more info:
	// // http://docs.wxwidgets.org/trunk/group__group__funcmacro__events.html#ga0cf60a1ad3a5f1e659f7ae591570f58d

	assert(wxIsMainThread());

	wxCommandEvent eventNew(CHECKUPDATE_FINISHED_EVENT);

	// String
	wxString* msg = static_cast<wxString*>(event.GetClientData());
	eventNew.SetString(wxString(msg->mb_str(wxConvUTF8), wxConvUTF8)); // Take a deep copy of the string
	delete msg;
	
	// Status code
	eventNew.SetInt(event.GetInt());
	
	// Finish processing old event
	event.Skip(true); 

	// Fire new event. Use this instead of wxQueueEvent for wx2.8 compatibility
	wxPostEvent(this, eventNew); 
}

CheckUpdates::CheckUpdates()
: m_threadRunning(false)
{
}

CheckUpdates::~CheckUpdates()
{
	// Wait for the thread to finish
	while (m_threadRunning)
		wxThread::This()->Sleep(1);
}

void CheckUpdates::Start()
{
	m_threadRunning = true;
	new CheckUpdatesWorker(*this);
}

CheckUpdates::CheckUpdatesWorker::CheckUpdatesWorker(CheckUpdates& handler)
: wxThread(wxTHREAD_DETACHED)
, m_handler(&handler)
{
	wxThreadError retval= this->Create();
	if (retval== wxTHREAD_NO_ERROR) retval= this->Run();

	if (retval!= wxTHREAD_NO_ERROR) {
		m_handler->m_threadRunning = false;

		wxCommandEvent event(THREAD_FINISHED_EVENT);
		
		// Store information string using SetClientData instead of SetString
		wxString* msg = new wxString(_("Error checking for updates. Try again later."));
		event.SetClientData(msg);

		event.SetInt(CheckUpdates::ERROR_CHECKING_NEW_VERSION);
		
		// Use this instead of wxQueueEvent for wx2.8 compatibility
		wxPostEvent(m_handler, event);  
	}
}

CheckUpdates::CheckUpdatesWorker::~CheckUpdatesWorker()
{
	m_handler->m_threadRunning = false;
}

wxThread::ExitCode CheckUpdates::CheckUpdatesWorker::Entry()
{
	std::string new_version;
	int result= check_updates(&new_version);
	wxString* msg = NULL;
	wxCommandEvent event(THREAD_FINISHED_EVENT);
	
	switch (result) {
		case 1: // newer version available
			msg = new wxString(new_version.c_str(), wxConvUTF8);
			event.SetInt(CheckUpdates::NEW_VERSION_AVAILABLE);
			break;
		case 0: // no newer version available
		case -1: // local version newer than remote!
			msg = new wxString(new_version.c_str(), wxConvUTF8);
			event.SetInt(CheckUpdates::NO_NEW_VERSION_AVAILABLE);
			break;
		case -2: // cannot resolve host name
			msg = new wxString(_("Cannot resolve host name: "));
			msg->Append(_T(UPDATE_HOSTNAME));
			event.SetInt(CheckUpdates::ERROR_CHECKING_NEW_VERSION);
			break;
		case -3: // cannot connect to host
			msg = new wxString(_("Conection failed: "));
			msg->Append(_T(UPDATE_HOSTNAME));
			event.SetInt(CheckUpdates::ERROR_CHECKING_NEW_VERSION);
			break;
		case -4: // file does not exist (on server)
			msg = new wxString(_("Sorry. Version file not found. Please report us."));
			event.SetInt(CheckUpdates::ERROR_CHECKING_NEW_VERSION);
			break;
		case -5: // generic error
			msg = new wxString(_("Sorry. Something bad happened."));
			event.SetInt(CheckUpdates::ERROR_CHECKING_NEW_VERSION);
			break;
		default:
			assert (false);
	}

	// Store information string using SetClientData instead of SetString
	event.SetClientData(msg);

	// Use this instead of wxQueueEvent for wx2.8 compatibility
	wxPostEvent(m_handler, event);
	
	return ExitCode(0);
}

}
