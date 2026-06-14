//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Render command definitions for VGUI2 -> NanoVG bridge.
//          These commands are produced by McSurface during paint traversal
//          and consumed by Java/NanoVG for actual rendering.
//
// $NoKeywords: $
//=============================================================================//

#ifndef RENDER_CMD_H
#define RENDER_CMD_H

#include <vector>
#include <string>

//-----------------------------------------------------------------------------
// Render command types
// Must match Java RenderCmd.type values
//-----------------------------------------------------------------------------
enum RenderCmdType_t
{
	CMD_RECTANGLE     = 1,
	CMD_BORDER        = 2,
	CMD_IMAGE         = 3,
	CMD_SCISSOR_START = 4,
	CMD_SCISSOR_END   = 5,
	CMD_TEXT          = 6,
	CMD_LINE          = 7,
	CMD_TEXTURED_RECT = 8,
};

//-----------------------------------------------------------------------------
// RenderCmd - single draw command
//          Produced by McSurface, consumed by Java UiRenderer.
//          All coordinates are in absolute screen space.
//-----------------------------------------------------------------------------
struct RenderCmd
{
	float x, y, w, h;        // Position and size
	float r, g, b, a;        // Color (0.0 - 1.0)
	float rtl, rtr, rbl, rbr; // Corner radii (for rounded rects)
	float borderW;            // Border width
	int   type;               // RenderCmdType_t
	std::wstring text;        // For CMD_TEXT
	int   fontId;             // Font handle
	int   fontSz;             // Font size in pixels
	int   lineH;              // Line height
	int   imgId;              // Texture/image ID for CMD_IMAGE/CMD_TEXTURED_RECT
};

//-----------------------------------------------------------------------------
// RenderCmdList - collection of render commands for one frame
//-----------------------------------------------------------------------------
typedef std::vector<RenderCmd> RenderCmdList;

#endif // RENDER_CMD_H
