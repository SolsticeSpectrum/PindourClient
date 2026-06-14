#========= Copyright Valve Corporation, All rights reserved. ============#
#
# Purpose: CMake build for VGUI2 JNI bridge.
#          Builds libpindour.so that links against the standalone vgui2
#          static library and provides JNI entry points for Minecraft.
#
#==========================================================================

cmake_minimum_required(VERSION 3.10)
project(vgui2_jni CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# Find JNI
find_package(JNI REQUIRED)

# Build the VGUI2 static library as a subdirectory
add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../vgui2 ${CMAKE_CURRENT_BINARY_DIR}/vgui2)

# JNI bridge sources
set(JNI_SOURCES
	src/mc_surface.cpp
	src/mc_system.cpp
	src/mc_filesystem.cpp
	src/jni_bridge.cpp
)

# Build shared library (this is what gets loaded by Java)
add_library(pindour SHARED ${JNI_SOURCES})

# Include paths
target_include_directories(pindour PRIVATE
	${JNI_INCLUDE_DIRS}
	${CMAKE_CURRENT_SOURCE_DIR}/src
	${CMAKE_CURRENT_SOURCE_DIR}/../vgui2/standalone
	${CMAKE_CURRENT_SOURCE_DIR}/../vgui2/public
	${CMAKE_CURRENT_SOURCE_DIR}/../vgui2
	${CMAKE_CURRENT_SOURCE_DIR}/../vgui2/vgui_controls
	${CMAKE_CURRENT_SOURCE_DIR}/../vgui2/thirdparty
)

# Definitions
if(UNIX AND NOT APPLE)
	target_compile_definitions(pindour PRIVATE POSIX LINUX _LINUX)
elseif(APPLE)
	target_compile_definitions(pindour PRIVATE POSIX OSX)
endif()

# Compiler flags
if(CMAKE_CXX_COMPILER_ID MATCHES "GNU|Clang")
	target_compile_options(pindour PRIVATE
		-fpermissive
		-Wno-unknown-pragmas
		-Wno-template-body
		-Wno-write-strings
		-Wno-unused-variable
		-Wno-sign-compare
		-Wno-narrowing
		-Wno-deprecated
		-Wno-reorder
		-Wno-format
	)
endif()

# Link against VGUI2 static library
# --whole-archive forces ALL object files from the static lib to be included,
# which is required because VGUI2 uses EXPOSE_SINGLE_INTERFACE macros that
# register interfaces via static constructors. Without this, the linker
# strips those .o files since nothing directly references them.
target_link_libraries(pindour PRIVATE -Wl,--whole-archive vgui2 -Wl,--no-whole-archive)

# Output name: libpindour.so
set_target_properties(pindour PROPERTIES
	OUTPUT_NAME "pindour"
	PREFIX "lib"
)
