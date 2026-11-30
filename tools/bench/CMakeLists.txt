# OpenViacam test bench (plan step B0).
# Copyright (C) 2026 OpenViacam contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Two console programs:
#   ov-synthvideo  makes test videos with a known face path
#   ov-replay      runs the original tracker on a video and prints metrics
# Switch on with: cmake --preset windows-x64-release -DOV_BUILD_TOOLS=ON

find_package(OpenCV CONFIG REQUIRED COMPONENTS core imgproc videoio)

# ---------------------------------------------------------- ov-synthvideo
add_executable(ov-synthvideo synthvideo.cpp)
target_compile_definitions(ov-synthvideo PRIVATE ${OPENVIACAM_DEFINES})
# wxWidgets reads the face image (this OpenCV build has no JPEG decoder).
target_link_libraries(ov-synthvideo PRIVATE wx::core wx::base ${OpenCV_LIBS}
    comctl32 rpcrt4 winmm ws2_32)

# -------------------------------------------------------------- ov-replay
# The original file src/visionpipeline.cpp and src/paths.cpp are built
# into the tool without any change.
add_executable(ov-replay
    replay.cpp
    "${PROJECT_SOURCE_DIR}/src/visionpipeline.cpp"
    "${PROJECT_SOURCE_DIR}/src/paths.cpp"
)
target_include_directories(ov-replay PRIVATE
    "${PROJECT_SOURCE_DIR}/src"
    "${PROJECT_SOURCE_DIR}"
    "${PROJECT_BINARY_DIR}/generated"
)
target_compile_definitions(ov-replay PRIVATE ${OPENVIACAM_DEFINES})
target_link_libraries(ov-replay PRIVATE
    ov_wxcamwindow ov_wxutil ov_creavision ov_simplelog
    wx::core wx::base
    ${OpenCV_LIBS}
    comctl32 rpcrt4 winmm ws2_32
)
# The tracker looks for the face model next to the program.
add_custom_command(TARGET ov-replay POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy_if_different
        "${PROJECT_SOURCE_DIR}/src/data/haarcascade_frontalface_default.xml"
        "$<TARGET_FILE_DIR:ov-replay>"
    COMMENT "Copy the face model next to ov-replay"
    VERBATIM
)
