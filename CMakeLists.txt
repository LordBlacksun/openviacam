# OpenViacam: CMake build for Windows x64 (plan step A1).
#
# This build is for Windows only. On Linux, the Autotools build
# (configure.ac, Makefile.am) is still the build to use.
#
# Dependencies come from vcpkg in manifest mode (vcpkg.json).
# Build with a preset from a Developer PowerShell for Visual Studio:
#   cmake --preset windows-x64-release
#   cmake --build --preset windows-x64-release

cmake_minimum_required(VERSION 4.0)

# The version stays at the last upstream release until the first
# OpenViacam release (plan step A5).
project(openviacam VERSION 2.2.3 LANGUAGES C CXX RC)

if(NOT WIN32)
    message(FATAL_ERROR "This CMake build is for Windows only. On Linux, use the Autotools build.")
endif()

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# Static C runtime, to match the vcpkg triplet x64-windows-static.
set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")

find_package(OpenCV CONFIG REQUIRED COMPONENTS core imgproc objdetect video videoio)
find_package(wxWidgets CONFIG REQUIRED COMPONENTS core base adv html xrc xml net aui richtext)

# config.h: the code reads only VERSION from it.
configure_file(cmake/config.h.in "${CMAKE_CURRENT_BINARY_DIR}/generated/config.h" @ONLY)

# versioninfo.rc: the name, the publisher and the version that Windows shows
# for eviacam.exe (Q67). A separate file, so that src/gui.rc stays original.
configure_file(cmake/versioninfo.rc.in "${CMAKE_CURRENT_BINARY_DIR}/generated/versioninfo.rc" @ONLY)

set(OPENVIACAM_DEFINES
    WIN32 _WINDOWS __WXMSW__ NOPCH UNICODE _UNICODE
    _CRT_SECURE_NO_WARNINGS
    _HAS_STD_BYTE=0
)

# The secure update check (decision D10): HTTPS to the GitHub Releases API,
# notify only, off until the user says yes. Turn it off with -DOV_UPDATES_CHECK=OFF.
option(OV_UPDATES_CHECK "Build the secure update check" ON)
if(OV_UPDATES_CHECK)
    list(APPEND OPENVIACAM_DEFINES ENABLE_UPDATES_CHECK)
endif()

# ---------------------------------------------------------------- simplelog
add_library(ov_simplelog STATIC simplelog/simplelog.c)
target_include_directories(ov_simplelog PUBLIC simplelog)
target_compile_definitions(ov_simplelog PRIVATE ${OPENVIACAM_DEFINES})

# --------------------------------------------------------------- creavision
add_library(ov_creavision STATIC
    creavision/crvcamera.cpp
    creavision/crvcamera_cv.cpp
    creavision/crvcamera_enum.cpp
    creavision/crvcamera_wdm.cpp
    creavision/crvimage.cpp
    creavision/crvnormroi.cpp
    creavision/videoInput.cpp
)
target_include_directories(ov_creavision PUBLIC creavision)
target_compile_definitions(ov_creavision PRIVATE ${OPENVIACAM_DEFINES})
target_link_libraries(ov_creavision PUBLIC ov_simplelog ${OpenCV_LIBS} strmiids quartz uuid ole32 oleaut32)

# ------------------------------------------------------------------- wxutil
add_library(ov_wxutil STATIC
    wxutil/configbase.cpp
    wxutil/configmanager.cpp
    wxutil/mousecontrol.cpp
    wxutil/timeutil.cpp
    wxutil/waittime.cpp
    wxutil/warnbaroverlap.cpp
    wxutil/wxappbar.cpp
)
target_include_directories(ov_wxutil PUBLIC wxutil)
target_compile_definitions(ov_wxutil PRIVATE ${OPENVIACAM_DEFINES})
target_link_libraries(ov_wxutil PUBLIC ov_simplelog wx::core wx::base)

# -------------------------------------------------------------- wxcamwindow
add_library(ov_wxcamwindow STATIC
    wxcamwindow/camwindow.cpp
    wxcamwindow/capturethread.cpp
    wxcamwindow/visiblenormroi.cpp
    wxcamwindow/wxnormroi.cpp
)
target_include_directories(ov_wxcamwindow PUBLIC wxcamwindow)
target_compile_definitions(ov_wxcamwindow PRIVATE ${OPENVIACAM_DEFINES})
target_link_libraries(ov_wxcamwindow PUBLIC ov_creavision wx::core wx::base)

# ------------------------------------------------------------ the program
# The executable keeps its original name in step A1, so that the
# original code (for example the autostart code) works unchanged.
add_executable(eviacam WIN32
    src/cautostart.cpp
    src/checkupdates.cpp
    src/checkupdates_manager.cpp
    src/checkupdates_ui.cpp
    src/clickwindow.cpp
    src/clickwindowbitmap.cpp
    src/clickwindowcontroller.cpp
    src/clickwindowtext.cpp
    src/cmotioncalibration.cpp
    src/cvisualalert.cpp
    src/dwellclick.cpp
    src/eviacamapp.cpp
    src/gestureclick.cpp
    src/hotkeymanager.cpp
    src/keyboardcode.cpp
    src/paths.cpp
    src/pointeraction.cpp
    src/viacamcontroller.cpp
    src/visionpipeline.cpp
    src/wabout.cpp
    src/wcameradialog.cpp
    src/wconfiguration.cpp
    src/wconfirmcalibration.cpp
    src/website.cpp
    src/wgetkey.cpp
    src/wmotioncalibrationx.cpp
    src/wmotioncalibrationy.cpp
    src/wviacam.cpp
    src/wwizard.cpp
    src/wwizardmanager.cpp
    src/gui.rc
    "${CMAKE_CURRENT_BINARY_DIR}/generated/versioninfo.rc"
)
target_include_directories(eviacam PRIVATE
    src
    "${CMAKE_CURRENT_SOURCE_DIR}"
    "${CMAKE_CURRENT_BINARY_DIR}/generated"
)
target_compile_definitions(eviacam PRIVATE ${OPENVIACAM_DEFINES})
target_link_libraries(eviacam PRIVATE
    ov_wxcamwindow ov_wxutil ov_creavision ov_simplelog
    wx::core wx::base wx::adv wx::html wx::xrc wx::xml wx::net wx::aui wx::richtext
    ${OpenCV_LIBS}
    comctl32 rpcrt4 winmm ws2_32
)

# ------------------------------------------------------- translations
# Compile each po/<lang>.po into <exe folder>/<lang>/LC_MESSAGES/eviacam.mo.
# wxWidgets looks in the folder of the executable (the wxStandardPaths
# resources directory), so this works from any current directory.
# The tool is msgfmt.py from CPython (see tools/i18n/SOURCE.md).
# It needs only Python. The gettext tools take too long to build.
find_package(Python3 REQUIRED COMPONENTS Interpreter)

file(GLOB OV_PO_FILES "${CMAKE_CURRENT_SOURCE_DIR}/po/*.po")
set(OV_MO_STAMPS "")
file(MAKE_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/mo")
foreach(po_file ${OV_PO_FILES})
    get_filename_component(lang "${po_file}" NAME_WE)
    set(mo_dir "$<TARGET_FILE_DIR:eviacam>/${lang}/LC_MESSAGES")
    set(stamp "${CMAKE_CURRENT_BINARY_DIR}/mo/${lang}.stamp")
    add_custom_command(
        OUTPUT "${stamp}"
        COMMAND ${CMAKE_COMMAND} -E make_directory "${mo_dir}"
        COMMAND "${Python3_EXECUTABLE}" -I "${CMAKE_CURRENT_SOURCE_DIR}/tools/i18n/msgfmt.py"
                -o "${mo_dir}/eviacam.mo" "${po_file}"
        # msgfmt.py exits with 0 also when it cannot write the file.
        # This command fails if the .mo file does not exist.
        COMMAND ${CMAKE_COMMAND} -E sha256sum "${mo_dir}/eviacam.mo"
        COMMAND ${CMAKE_COMMAND} -E touch "${stamp}"
        DEPENDS "${po_file}" "${CMAKE_CURRENT_SOURCE_DIR}/tools/i18n/msgfmt.py"
        COMMENT "Compile translation ${lang}"
        VERBATIM
    )
    list(APPEND OV_MO_STAMPS "${stamp}")
endforeach()

# The translations of wxWidgets itself (standard buttons such as "OK" and
# "Cancel"), from the wxWidgets source of the version in vcpkg.json, in
# po/wxstd/<lang>.po (see po/wxstd/SOURCE.md). The program loads the catalog
# "wxstd" (src/viacamcontroller.cpp), so it goes next to eviacam.mo.
file(GLOB OV_WXSTD_PO_FILES "${CMAKE_CURRENT_SOURCE_DIR}/po/wxstd/*.po")
foreach(po_file ${OV_WXSTD_PO_FILES})
    get_filename_component(lang "${po_file}" NAME_WE)
    set(mo_dir "$<TARGET_FILE_DIR:eviacam>/${lang}/LC_MESSAGES")
    set(stamp "${CMAKE_CURRENT_BINARY_DIR}/mo/wxstd-${lang}.stamp")
    add_custom_command(
        OUTPUT "${stamp}"
        COMMAND ${CMAKE_COMMAND} -E make_directory "${mo_dir}"
        COMMAND "${Python3_EXECUTABLE}" -I "${CMAKE_CURRENT_SOURCE_DIR}/tools/i18n/msgfmt.py"
                -o "${mo_dir}/wxstd.mo" "${po_file}"
        COMMAND ${CMAKE_COMMAND} -E sha256sum "${mo_dir}/wxstd.mo"
        COMMAND ${CMAKE_COMMAND} -E touch "${stamp}"
        DEPENDS "${po_file}" "${CMAKE_CURRENT_SOURCE_DIR}/tools/i18n/msgfmt.py"
        COMMENT "Compile wxWidgets translation ${lang}"
        VERBATIM
    )
    list(APPEND OV_MO_STAMPS "${stamp}")
endforeach()
add_custom_target(translations ALL DEPENDS ${OV_MO_STAMPS})

# --------------------------------------------------- run-time data files
# On Windows the program looks for its data next to the executable
# (wxStandardPaths::GetDataDir). Copy the data there after each build.
set(OV_DATA_FILES
    "${CMAKE_CURRENT_SOURCE_DIR}/src/data/haarcascade_frontalface_default.xml"
    "${CMAKE_CURRENT_SOURCE_DIR}/doc/click.wav"
    "${CMAKE_CURRENT_SOURCE_DIR}/doc/click2.wav"
    # The About box reads THANKS (src/wabout.cpp).
    "${CMAKE_CURRENT_SOURCE_DIR}/THANKS"
)
file(GLOB OV_DATA_IMAGES "${CMAKE_CURRENT_SOURCE_DIR}/doc/*.png")
file(GLOB OV_RESOURCE_FILES
    "${CMAKE_CURRENT_SOURCE_DIR}/src/resources/*.xrc"
    "${CMAKE_CURRENT_SOURCE_DIR}/src/resources/*.xpm"
)
add_custom_command(TARGET eviacam POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy_if_different ${OV_DATA_FILES} ${OV_DATA_IMAGES} "$<TARGET_FILE_DIR:eviacam>"
    COMMAND ${CMAKE_COMMAND} -E make_directory "$<TARGET_FILE_DIR:eviacam>/resources"
    COMMAND ${CMAKE_COMMAND} -E copy_if_different ${OV_RESOURCE_FILES} "$<TARGET_FILE_DIR:eviacam>/resources"
    COMMAND ${CMAKE_COMMAND} -E copy_directory "${CMAKE_CURRENT_SOURCE_DIR}/doc/help" "$<TARGET_FILE_DIR:eviacam>/help"
    COMMENT "Copy run-time data next to eviacam.exe"
    VERBATIM
)

# ------------------------------------------------------------- test bench
# Optional command-line tools to measure the tracker (plan step B0).
option(OV_BUILD_TOOLS "Build the test bench tools (tools/bench)" OFF)
if(OV_BUILD_TOOLS)
    add_subdirectory(tools/bench)
endif()
