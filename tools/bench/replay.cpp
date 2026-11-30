// ov-replay: run the original tracker on a video, frame by frame.
// Copyright (C) 2026 OpenViacam contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.
//
// Use:
//   ov-replay VIDEO --out OUT.csv [--truth TRUTH.csv] [--no-flip]
//
// The program uses the class CVisionPipeline from src/visionpipeline.cpp
// without any change. It gives each frame to ProcessImage, as the
// capture thread of eviacam.exe does: a BGR cv::Mat, mirrored left to
// right (the original camera code mirrors each frame).
//
// THE FACE DETECTION THREAD
// CVisionPipeline starts a second thread that finds the face. That thread
// uses the wall clock, so its result depends on timing and the output
// would change from run to run. To make the replay repeatable, this
// program holds the lock that the thread needs (m_imageCopyMutex) for the
// whole run. The thread then waits and does nothing. The program itself
// calls the same detection function (ComputeFaceTrackArea) from the main
// thread, on a fixed frame schedule: first at frame 1, then every 400 ms
// of video time (12 frames at 30 fps) while no new face is waiting. The
// original thread has the same 400 ms period. The program reaches the
// private members of the class with the standard "explicit instantiation"
// method, so no original file changes.
//
// The output "face_found" is 1 when a face was detected in the last 5 s of
// video time (the original uses 5 s of wall-clock time).

#include "visionpipeline.h"
#include "paths.h"

#include <opencv2/core.hpp>
#include <opencv2/imgproc.hpp>
#include <opencv2/videoio.hpp>

#include <wx/init.h>
#include <wx/thread.h>

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

// ---------------------------------------- access to private members
template <typename Tag, typename Tag::type M>
struct Rob {
    friend typename Tag::type Get(Tag) { return M; }
};
struct TDetect {
    typedef void (CVisionPipeline::*type)(const cv::Mat&);
    friend type Get(TDetect);
};
struct TStatus {
    typedef int CVisionPipeline::*type;
    friend type Get(TStatus);
};
struct TPrev {
    typedef cv::Mat CVisionPipeline::*type;
    friend type Get(TPrev);
};
struct TLock {
    typedef wxCriticalSection CVisionPipeline::*type;
    friend type Get(TLock);
};
template struct Rob<TDetect, &CVisionPipeline::ComputeFaceTrackArea>;
template struct Rob<TStatus, &CVisionPipeline::m_faceLocationStatus>;
template struct Rob<TPrev, &CVisionPipeline::m_imgPrev>;
template struct Rob<TLock, &CVisionPipeline::m_imageCopyMutex>;

namespace {

struct Row {
    int frame;
    double vx, vy;
    int found;
};

std::string ExeDir(const char* argv0) {
    std::string s(argv0);
    size_t k = s.find_last_of("\\/");
    return k == std::string::npos ? std::string(".") : s.substr(0, k);
}

// ------------------------------------------------------------- replay

bool Replay(const std::string& video, bool flip, const std::string& dataDir,
            std::vector<Row>& rows) {
    // The default reader decodes MJPG with the Windows media library. The
    // built-in MJPEG reader of OpenCV cannot be used: it needs the JPEG
    // decoder of OpenCV, and this build has none.
    cv::VideoCapture cap(video);
    if (!cap.isOpened()) {
        std::fprintf(stderr, "Cannot open the video: %s\n", video.c_str());
        return false;
    }
    double fps = cap.get(cv::CAP_PROP_FPS);
    if (fps < 1.0) fps = 30.0;
    const int detectEvery = std::max(1, (int)std::lround(0.4 * fps));
    const int foundWindow = (int)std::lround(5.0 * fps);

    eviacam::SetDataDir(wxString::FromUTF8(dataDir.c_str()));

    CVisionPipeline vp;
    if (!vp.IsTrackFaceAllowed()) {
        std::fprintf(stderr, "The face model was not loaded from: %s\n", dataDir.c_str());
        return false;
    }

    // Hold the lock of the face detection thread (see the top of the file).
    // The lock can be taken again by this thread, so ProcessImage still works.
    wxCriticalSection& lock = vp.*Get(TLock());
    lock.Enter();

    int lastDetect = -1000000;
    cv::Mat frame;
    for (int i = 0;; i++) {
        if (!cap.read(frame) || frame.empty()) break;
        if (flip) cv::flip(frame, frame, 1);

        // The work of the face detection thread, on a fixed schedule.
        cv::Mat& prev = vp.*Get(TPrev());
        int& status = vp.*Get(TStatus());
        if (i > 0 && (i % detectEvery) == 1 % detectEvery && status == 0 && !prev.empty()) {
            (vp.*Get(TDetect()))(prev);
            if (status == 1) lastDetect = i;
        }

        float vx = 0, vy = 0;
        vp.ProcessImage(frame, vx, vy);
        Row r;
        r.frame = i;
        r.vx = vx;
        r.vy = vy;
        r.found = (i - lastDetect) < foundWindow ? 1 : 0;
        rows.push_back(r);
    }
    lock.Leave();
    if (rows.empty()) {
        std::fprintf(stderr, "No frame could be read from: %s\n", video.c_str());
        return false;
    }
    return true;
}

// ------------------------------------------------------------ metrics

struct Truth {
    std::vector<double> x, y;
};

bool ReadTruth(const std::string& path, Truth& t) {
    FILE* f = std::fopen(path.c_str(), "r");
    if (!f) return false;
    char line[512];
    std::fgets(line, sizeof line, f);  // header
    while (std::fgets(line, sizeof line, f)) {
        int fr;
        double ts, x, y, a;
        if (std::sscanf(line, "%d,%lf,%lf,%lf,%lf", &fr, &ts, &x, &y, &a) == 5) {
            t.x.push_back(x);
            t.y.push_back(y);
        }
    }
    std::fclose(f);
    return !t.x.empty();
}

const double kNaN = std::nan("");

double Mean(const std::vector<double>& v) {
    if (v.empty()) return kNaN;
    double s = 0;
    for (double d : v) s += d;
    return s / v.size();
}

double Std(const std::vector<double>& v) {
    if (v.size() < 2) return kNaN;
    double m = Mean(v), s = 0;
    for (double d : v) s += (d - m) * (d - m);
    return std::sqrt(s / v.size());
}

// Pearson correlation. Result is NaN when one series does not change.
double Corr(const std::vector<double>& a, const std::vector<double>& b) {
    if (a.size() != b.size() || a.size() < 2) return kNaN;
    double ma = Mean(a), mb = Mean(b), sab = 0, saa = 0, sbb = 0;
    for (size_t i = 0; i < a.size(); i++) {
        sab += (a[i] - ma) * (b[i] - mb);
        saa += (a[i] - ma) * (a[i] - ma);
        sbb += (b[i] - mb) * (b[i] - mb);
    }
    if (saa < 1e-12 || sbb < 1e-12) return kNaN;
    return sab / std::sqrt(saa * sbb);
}

void PrintMetric(const char* name, double v) {
    if (std::isnan(v))
        std::printf("%s=NA\n", name);
    else
        std::printf("%s=%.4f\n", name, v);
}

// See README.md for the meaning of each number.
void Metrics(const std::vector<Row>& rows, const Truth& truth) {
    const double kNominalGain = 2.0;  // visionpipeline.cpp: xVel = 2.0 * dx
    size_t n = std::min(rows.size(), truth.x.size());
    if (n < 3) {
        std::fprintf(stderr, "Too few frames for metrics.\n");
        return;
    }
    // True velocity (px per frame) and tracker velocity in px per frame.
    std::vector<double> tx(n, 0.0), ty(n, 0.0), vx(n), vy(n);
    for (size_t i = 0; i < n; i++) {
        if (i > 0) {
            tx[i] = truth.x[i] - truth.x[i - 1];
            ty[i] = truth.y[i] - truth.y[i - 1];
        }
        vx[i] = rows[i].vx / kNominalGain;
        vy[i] = rows[i].vy / kNominalGain;
    }

    int found = 0;
    for (size_t i = 0; i < n; i++) found += rows[i].found;
    PrintMetric("face_found_pct", 100.0 * found / n);

    // Jitter: spread of tracker output on frames where the truth is still.
    std::vector<double> still;
    for (size_t i = 1; i < n; i++) {
        if (std::fabs(tx[i]) < 1e-9 && std::fabs(ty[i]) < 1e-9) {
            still.push_back(vx[i]);
            still.push_back(vy[i]);
        }
    }
    PrintMetric("jitter_still_px", still.empty() ? kNaN : Std(still));

    // Residual: spread of (tracker - truth) velocity on all frames.
    std::vector<double> res;
    for (size_t i = 1; i < n; i++) {
        res.push_back(vx[i] - tx[i]);
        res.push_back(vy[i] - ty[i]);
    }
    PrintMetric("residual_px", Std(res));

    // Drift: integrated tracker motion minus true net displacement.
    double sumx = 0, sumy = 0;
    for (size_t i = 1; i < n; i++) {
        sumx += vx[i];
        sumy += vy[i];
    }
    double ex = sumx - (truth.x[n - 1] - truth.x[0]);
    double ey = sumy - (truth.y[n - 1] - truth.y[0]);
    PrintMetric("drift_px", std::sqrt(ex * ex + ey * ey));

    // Pooled series: x and y one after the other.
    std::vector<double> pv(vx.begin() + 1, vx.begin() + n), pt(tx.begin() + 1, tx.begin() + n);
    pv.insert(pv.end(), vy.begin() + 1, vy.begin() + n);
    pt.insert(pt.end(), ty.begin() + 1, ty.begin() + n);
    PrintMetric("corr", Corr(pv, pt));

    // Fitted gain: tracker output (px, nominal scale) per true px.
    double stt = 0, svt = 0;
    for (size_t i = 0; i < pv.size(); i++) {
        stt += pt[i] * pt[i];
        svt += pv[i] * pt[i];
    }
    PrintMetric("gain", stt > 1e-9 ? svt / stt : kNaN);

    // Lag: the shift L (frames) with the highest correlation between
    // tracker output at frame i+L and truth at frame i. L > 0: tracker late.
    const int kMaxLag = 5;
    double best = -2, bestLag = kNaN;
    for (int L = -kMaxLag; L <= kMaxLag; L++) {
        std::vector<double> a, b;
        for (size_t i = 1; i < n; i++) {
            long j = (long)i + L;
            if (j < 1 || j >= (long)n) continue;
            a.push_back(vx[j]);
            b.push_back(tx[i]);
            a.push_back(vy[j]);
            b.push_back(ty[i]);
        }
        double c = Corr(a, b);
        if (!std::isnan(c) && c > best + 1e-9) {
            best = c;
            bestLag = L;
        }
    }
    PrintMetric("lag_frames", bestLag);
}

}  // namespace

int main(int argc, char** argv) {
    std::string video, outPath, truthPath;
    bool flip = true;
    for (int i = 1; i < argc; i++) {
        if (!std::strcmp(argv[i], "--out") && i + 1 < argc) {
            outPath = argv[++i];
        } else if (!std::strcmp(argv[i], "--truth") && i + 1 < argc) {
            truthPath = argv[++i];
        } else if (!std::strcmp(argv[i], "--no-flip")) {
            flip = false;
        } else if (argv[i][0] != '-' && video.empty()) {
            video = argv[i];
        } else {
            std::fprintf(stderr, "Unknown or incomplete option: %s\n", argv[i]);
            return 2;
        }
    }
    if (video.empty() || outPath.empty()) {
        std::fprintf(stderr, "Use: ov-replay VIDEO --out OUT.csv [--truth TRUTH.csv] [--no-flip]\n");
        return 2;
    }
    Truth truth;
    if (!truthPath.empty() && !ReadTruth(truthPath, truth)) {
        std::fprintf(stderr, "Cannot read the truth file: %s\n", truthPath.c_str());
        return 1;
    }

    if (!wxInitialize()) {
        std::fprintf(stderr, "wxWidgets did not start.\n");
        return 1;
    }
    std::vector<Row> rows;
    bool ok = Replay(video, flip, ExeDir(argv[0]), rows);
    wxUninitialize();
    if (!ok) return 1;

    FILE* f = std::fopen(outPath.c_str(), "w");
    if (!f) {
        std::fprintf(stderr, "Cannot open file for writing: %s\n", outPath.c_str());
        return 1;
    }
    std::fprintf(f, "frame,vx,vy,face_found\n");
    for (const Row& r : rows) std::fprintf(f, "%d,%.6f,%.6f,%d\n", r.frame, r.vx, r.vy, r.found);
    std::fclose(f);
    std::printf("frames=%zu\n", rows.size());

    if (!truthPath.empty()) Metrics(rows, truth);
    return 0;
}
