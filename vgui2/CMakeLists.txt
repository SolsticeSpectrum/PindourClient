#========= Copyright Valve Corporation, All rights reserved. ============#
#
# Purpose: CMake build for standalone VGUI2 library
#          Builds libvgui2.a static library from Thanatos-Launcher's
#          VGUI2 code with self-contained tier0/tier1 replacements.
#
#==========================================================================

cmake_minimum_required(VERSION 3.10)
project(vgui2_standalone CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

#--------------------------------------------------------------------------
# Include paths
#--------------------------------------------------------------------------
include_directories(
	${CMAKE_CURRENT_SOURCE_DIR}/standalone
	${CMAKE_CURRENT_SOURCE_DIR}/public
	${CMAKE_CURRENT_SOURCE_DIR}
	${CMAKE_CURRENT_SOURCE_DIR}/vgui_controls
)

#--------------------------------------------------------------------------
# Compiler definitions
#--------------------------------------------------------------------------
if(UNIX AND NOT APPLE)
	add_definitions(-DPOSIX -DLINUX -D_LINUX)
elseif(APPLE)
	add_definitions(-DPOSIX -DOSX)
elseif(WIN32)
	add_definitions(-D_WIN32)
endif()

#--------------------------------------------------------------------------
# Compiler flags
#--------------------------------------------------------------------------
add_definitions(-DSTATIC_TIER0=1)
set(CMAKE_BUILD_TYPE Debug CACHE STRING "" FORCE)

if(CMAKE_CXX_COMPILER_ID MATCHES "GNU|Clang")
	add_compile_options(
		-fpermissive
		-Wno-unknown-pragmas
		-Wno-template-body
		-Wno-write-strings
		-Wno-unused-variable
		-Wno-unused-but-set-variable
		-Wno-sign-compare
		-Wno-narrowing
		-Wno-deprecated
		-Wno-reorder
		-Wno-unused-function
		-Wno-parentheses
		-Wno-switch
		-Wno-format
	)
endif()

#--------------------------------------------------------------------------
# Standalone tier1 support library (KeyValues, strtools, etc.)
#--------------------------------------------------------------------------
# Interface registration (global linked list)
set(SUPPORT_SOURCES
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/interface_static.cpp
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/KeyValues.cpp
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/utlsymbol.cpp
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/utlbuffer.cpp
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/strtools.cpp
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/characterset.cpp
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/generichash.cpp
	${CMAKE_CURRENT_SOURCE_DIR}/standalone/tier1/mempool.cpp
)

#--------------------------------------------------------------------------
# VGUI2 core source files
#--------------------------------------------------------------------------
set(VGUI2_CORE_SOURCES
	Bitmap.cpp
	Border.cpp
	Input.cpp
	LocalizedStringTable.cpp
	MemoryBitmap.cpp
	Scheme.cpp
	UnicodeFileHelpers.cpp
	vgui.cpp
	vgui_key_translation.cpp
	VGuiKeyValues.cpp
	VPanel.cpp
	VPanelWrapper.cpp
)

#--------------------------------------------------------------------------
# VGUI2 control source files
# All controls that successfully compile on Linux
#--------------------------------------------------------------------------
set(VGUI2_CONTROLS_SOURCES
	vgui_controls/AnalogBar.cpp
	vgui_controls/AnimatingImagePanel.cpp
	vgui_controls/AnimationController.cpp
	vgui_controls/BitmapImagePanel.cpp
	vgui_controls/BuildFactoryHelper.cpp
	vgui_controls/BuildGroup.cpp
	vgui_controls/Button.cpp
	vgui_controls/CircularProgressBar.cpp
	vgui_controls/ComboBox.cpp
	vgui_controls/ControllerMap.cpp
	vgui_controls/Controls.cpp
	vgui_controls/Divider.cpp
	vgui_controls/EditablePanel.cpp
	vgui_controls/ExpandButton.cpp
	vgui_controls/FocusNavGroup.cpp
	vgui_controls/Frame.cpp
	vgui_controls/GraphPanel.cpp
	vgui_controls/CheckButton.cpp
	vgui_controls/CheckButtonList.cpp
	vgui_controls/Image.cpp
	vgui_controls/ImageList.cpp
	vgui_controls/ImagePanel.cpp
	vgui_controls/InputDialog.cpp
	vgui_controls/KeyRepeat.cpp
	vgui_controls/Label.cpp
	vgui_controls/ListPanel.cpp
	vgui_controls/ListViewPanel.cpp
	vgui_controls/Menu.cpp
	vgui_controls/MenuBar.cpp
	vgui_controls/MenuButton.cpp
	vgui_controls/MenuItem.cpp
	vgui_controls/MessageBox.cpp
	vgui_controls/MessageDialog.cpp
	vgui_controls/Panel.cpp
	vgui_controls/PanelListPanel.cpp
	vgui_controls/ProgressBar.cpp
	vgui_controls/ProgressBox.cpp
	vgui_controls/PropertyDialog.cpp
	vgui_controls/PropertyPage.cpp
	vgui_controls/PropertySheet.cpp
	vgui_controls/QueryBox.cpp
	vgui_controls/RadioButton.cpp
	vgui_controls/RichText.cpp
	vgui_controls/RotatingProgressBar.cpp
	vgui_controls/savedocumentquery.cpp
	vgui_controls/ScrollableEditablePanel.cpp
	vgui_controls/ScrollBar.cpp
	vgui_controls/ScrollBarSlider.cpp
	vgui_controls/SectionedListPanel.cpp
	vgui_controls/Slider.cpp
	vgui_controls/Splitter.cpp
	vgui_controls/subrectimage.cpp
	vgui_controls/TextEntry.cpp
	vgui_controls/TextImage.cpp
	vgui_controls/ToggleButton.cpp
	vgui_controls/Tooltip.cpp
	vgui_controls/ToolWindow.cpp
	vgui_controls/TreeView.cpp
	vgui_controls/TreeViewListControl.cpp
	vgui_controls/URLLabel.cpp
	vgui_controls/vgui_controls.cpp
	vgui_controls/WizardPanel.cpp
	vgui_controls/WizardSubPanel.cpp
)

# Excluded: consoledialog.cpp (ConVar), HTML.cpp (CEF/Steam),
#           BuildModeDialog.cpp (MessageBox ctor), FileOpenDialog.cpp (WIN32),
#           DirectorySelectDialog.cpp (WIN32)

#--------------------------------------------------------------------------
# Build the static library
#--------------------------------------------------------------------------
add_library(vgui2 STATIC
	${SUPPORT_SOURCES}
	${VGUI2_CORE_SOURCES}
	${VGUI2_CONTROLS_SOURCES}
)

target_compile_definitions(vgui2 PRIVATE
	STATIC_TIER0=1
)
