// ov-synthvideo: make test videos with a known face path.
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
//   ov-synthvideo --face face.jpg --outdir DIR [--scenario NAME|all] [--plain]
//                 [--noise SIGMA]   (camera noise, default 2.0 grey levels; 0 = none)
//   ov-synthvideo --list
//
// For each scenario the program writes DIR/NAME.avi (MJPG, 640x480, 30 fps)
// and DIR/NAME.truth.csv (frame,time_s,x_px,y_px,angle_deg).
// The program uses fixed seeds and no clock. The same input gives the same
// output.

#include <opencv2/core.hpp>
#include <opencv2/imgproc.hpp>
#include <opencv2/videoio.hpp>

#include <wx/image.h>
#include <wx/init.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <functional>
#include <string>
#include <vector>

namespace {

const int kWidth = 640;
const int kHeight = 480;
const double kFps = 30.0;
const int kFrames = 300;          // 10 seconds
const double kCenterX = 320.0;
const double kCenterY = 240.0;
const int kPhotoHeight = 330;     // face photo height in the video, in pixels
const double kPi = 3.14159265358979323846;

struct Pose {
    double x;
    double y;
    double angle;  // degrees
};

typedef std::vector<Pose> Path;

// ------------------------------------------------------------ the paths

Path MakeStill() {
    return Path(kFrames, Pose{kCenterX, kCenterY, 0.0});
}

// One slow sweep: 100 px at 0.1 Hz on x, 40 px at 0.15 Hz on y.
Path MakeSlowPan() {
    Path p;
    for (int i = 0; i < kFrames; i++) {
        double t = i / kFps;
        p.push_back(Pose{kCenterX + 100.0 * std::sin(2 * kPi * 0.10 * t),
                         kCenterY + 40.0 * std::sin(2 * kPi * 0.15 * t), 0.0});
    }
    return p;
}

// A circle of 70 px radius, 0.25 Hz (peak speed about 3.7 px per frame).
Path MakeCircle() {
    Path p;
    for (int i = 0; i < kFrames; i++) {
        double t = i / kFps;
        p.push_back(Pose{kCenterX + 70.0 * std::cos(2 * kPi * 0.25 * t),
                         kCenterY + 70.0 * std::sin(2 * kPi * 0.25 * t), 0.0});
    }
    return p;
}

// Add a tremor model to a path. The model is two sine waves per axis
// (4 to 6 Hz), a small roll, and seeded Gaussian noise.
void AddTremor(Path& p, unsigned seed) {
    cv::RNG rng(seed);
    const double fx1 = 5.0, fx2 = 4.3, fy1 = 5.7, fy2 = 4.1, fr = 4.8;
    double ph[5];
    for (int k = 0; k < 5; k++) ph[k] = rng.uniform(0.0, 2 * kPi);
    for (size_t i = 0; i < p.size(); i++) {
        double t = i / kFps;
        p[i].x += 1.5 * std::sin(2 * kPi * fx1 * t + ph[0]) +
                  0.8 * std::sin(2 * kPi * fx2 * t + ph[1]) +
                  rng.gaussian(0.3);
        p[i].y += 1.0 * std::sin(2 * kPi * fy1 * t + ph[2]) +
                  0.6 * std::sin(2 * kPi * fy2 * t + ph[3]) +
                  rng.gaussian(0.3);
        p[i].angle += 0.5 * std::sin(2 * kPi * fr * t + ph[4]);
    }
}

Path MakeTremor() {
    Path p = MakeStill();
    AddTremor(p, 4242);
    return p;
}

// Sudden steps. Each step moves the face 15 to 40 px in 4 frames.
// The time between steps is 25 to 45 frames. The seed is fixed.
Path MakeJerks() {
    cv::RNG rng(777);
    Path p;
    double x = kCenterX, y = kCenterY;
    int next = 30;
    int stepLeft = 0;
    double sx = 0, sy = 0;
    for (int i = 0; i < kFrames; i++) {
        if (i == next) {
            double dx = rng.uniform(15.0, 40.0) * (rng.uniform(0, 2) ? 1 : -1);
            double dy = rng.uniform(15.0, 40.0) * (rng.uniform(0, 2) ? 1 : -1);
            // Keep the face inside the area of +-110 px (x) and +-70 px (y).
            if (std::fabs(x + dx - kCenterX) > 110.0) dx = -dx;
            if (std::fabs(y + dy - kCenterY) > 70.0) dy = -dy;
            sx = dx / 4.0;
            sy = dy / 4.0;
            stepLeft = 4;
            next = i + rng.uniform(25, 46);
        }
        if (stepLeft > 0) {
            x += sx;
            y += sy;
            stepLeft--;
        }
        p.push_back(Pose{x, y, 0.0});
    }
    return p;
}

Path MakePanTremor() {
    Path p = MakeSlowPan();
    AddTremor(p, 9191);
    return p;
}

struct Scenario {
    const char* name;
    const char* text;
    std::function<Path()> make;
};

std::vector<Scenario> Scenarios() {
    return {
        {"still", "The face does not move. Measures noise and drift at rest.", MakeStill},
        {"slow-pan", "Slow smooth sweep, 100 px x and 40 px y. Measures gain and lag.", MakeSlowPan},
        {"circle", "Circle of 70 px radius, 0.25 Hz. Measures tracking of fast motion.", MakeCircle},
        {"tremor", "Small 4-6 Hz oscillation and noise around a still point. Models involuntary movement.", MakeTremor},
        {"jerks", "Seeded sudden steps of 15-40 px in 4 frames. Measures loss of track.", MakeJerks},
        {"pan-tremor", "The slow pan with the tremor added. Models intended plus involuntary movement.", MakePanTremor},
    };
}

// ------------------------------------------------------------ the video

// A static, lightly textured background. The same seed gives the same image.
cv::Mat MakeBackground(bool plain) {
    cv::Mat bg(kHeight, kWidth, CV_8UC3, cv::Scalar(120, 120, 120));
    if (plain) return bg;
    cv::Mat noise(kHeight / 8, kWidth / 8, CV_8UC3);
    cv::RNG rng(31337);
    rng.fill(noise, cv::RNG::NORMAL, cv::Scalar::all(0), cv::Scalar::all(10));
    cv::Mat big;
    cv::resize(noise, big, bg.size(), 0, 0, cv::INTER_CUBIC);
    cv::add(bg, big, bg);
    return bg;
}

bool WriteScenario(const Scenario& sc, const cv::Mat& photo, const std::string& outdir,
                   bool plain, double noise) {
    Path path = sc.make();
    cv::Mat bg = MakeBackground(plain);

    std::string aviName = outdir + "/" + sc.name + ".avi";
    std::string csvName = outdir + "/" + sc.name + ".truth.csv";

    // The built-in MJPEG writer of OpenCV: no system codec is needed.
    cv::VideoWriter writer(aviName, cv::CAP_OPENCV_MJPEG, cv::VideoWriter::fourcc('M', 'J', 'P', 'G'), kFps,
                           cv::Size(kWidth, kHeight));
    if (!writer.isOpened()) {
        std::fprintf(stderr, "Cannot open video file for writing: %s\n", aviName.c_str());
        return false;
    }
    FILE* csv = std::fopen(csvName.c_str(), "w");
    if (!csv) {
        std::fprintf(stderr, "Cannot open file for writing: %s\n", csvName.c_str());
        return false;
    }
    std::fprintf(csv, "frame,time_s,x_px,y_px,angle_deg\n");

    cv::RNG noiseRng(2024);  // camera noise: fixed seed, new values each frame
    cv::Point2f photoCenter(photo.cols / 2.0f, photo.rows / 2.0f);
    for (size_t i = 0; i < path.size(); i++) {
        const Pose& q = path[i];
        // Rotate around the photo centre, then move the centre to (x, y).
        cv::Mat m = cv::getRotationMatrix2D(photoCenter, q.angle, 1.0);
        m.at<double>(0, 2) += q.x - photoCenter.x;
        m.at<double>(1, 2) += q.y - photoCenter.y;
        cv::Mat frame = bg.clone();
        cv::warpAffine(photo, frame, m, frame.size(), cv::INTER_LINEAR,
                       cv::BORDER_TRANSPARENT);
        if (noise > 0.0) {
            cv::Mat n(frame.size(), CV_16SC3), f16;
            noiseRng.fill(n, cv::RNG::NORMAL, cv::Scalar::all(0), cv::Scalar::all(noise));
            frame.convertTo(f16, CV_16SC3);
            f16 += n;
            f16.convertTo(frame, CV_8UC3);  // saturates at 0 and 255
        }
        writer.write(frame);
        std::fprintf(csv, "%d,%.4f,%.4f,%.4f,%.4f\n", (int)i, i / kFps, q.x, q.y, q.angle);
    }
    std::fclose(csv);
    writer.release();
    std::printf("%s: %zu frames -> %s\n", sc.name, path.size(), aviName.c_str());
    return true;
}

// Read the face image with wxWidgets. The OpenCV in this build has no JPEG
// decoder (vcpkg feature "jpeg" is off), but wxWidgets has one.
cv::Mat LoadPhoto(const std::string& path) {
    wxImage img;
    if (!img.LoadFile(wxString::FromUTF8(path.c_str())) || !img.IsOk()) return cv::Mat();
    cv::Mat rgb(img.GetHeight(), img.GetWidth(), CV_8UC3, img.GetData());
    cv::Mat bgr;
    cv::cvtColor(rgb, bgr, cv::COLOR_RGB2BGR);
    return bgr;
}

}  // namespace

int main(int argc, char** argv) {
    std::string facePath, outdir, which = "all";
    bool plain = false;
    double noise = 2.0;  // sigma of the camera noise, in grey levels
    for (int i = 1; i < argc; i++) {
        if (!std::strcmp(argv[i], "--list")) {
            for (const Scenario& s : Scenarios()) std::printf("%-11s %s\n", s.name, s.text);
            return 0;
        } else if (!std::strcmp(argv[i], "--face") && i + 1 < argc) {
            facePath = argv[++i];
        } else if (!std::strcmp(argv[i], "--outdir") && i + 1 < argc) {
            outdir = argv[++i];
        } else if (!std::strcmp(argv[i], "--scenario") && i + 1 < argc) {
            which = argv[++i];
        } else if (!std::strcmp(argv[i], "--noise") && i + 1 < argc) {
            noise = std::atof(argv[++i]);
        } else if (!std::strcmp(argv[i], "--plain")) {
            plain = true;
        } else {
            std::fprintf(stderr, "Unknown or incomplete option: %s\n", argv[i]);
            return 2;
        }
    }
    if (facePath.empty() || outdir.empty()) {
        std::fprintf(stderr,
                     "Use: ov-synthvideo --face FILE --outdir DIR [--scenario NAME|all] [--plain] [--noise SIGMA]\n"
                     "     ov-synthvideo --list\n");
        return 2;
    }

    if (!wxInitialize()) {
        std::fprintf(stderr, "wxWidgets did not start.\n");
        return 1;
    }
    wxInitAllImageHandlers();
    cv::Mat photo = LoadPhoto(facePath);
    if (photo.empty()) {
        std::fprintf(stderr, "Cannot read the face image: %s\n", facePath.c_str());
        return 1;
    }
    double scale = (double)kPhotoHeight / photo.rows;
    cv::resize(photo, photo, cv::Size(), scale, scale, cv::INTER_AREA);

    bool found = false, ok = true;
    for (const Scenario& s : Scenarios()) {
        if (which != "all" && which != s.name) continue;
        found = true;
        ok = WriteScenario(s, photo, outdir, plain, noise) && ok;
    }
    if (!found) {
        std::fprintf(stderr, "Unknown scenario: %s (use --list)\n", which.c_str());
        return 2;
    }
    wxUninitialize();
    return ok ? 0 : 1;
}
