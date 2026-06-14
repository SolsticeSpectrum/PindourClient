//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: Minecraft VGUI2 surface implementation.
//          Captures all ISurface draw calls into RenderCmd objects
//          for rendering by Java/NanoVG on the Minecraft side.
//          Uses stb_truetype for font metrics (layout).
//
// $NoKeywords: $
//=============================================================================//

#ifndef MC_SURFACE_H
#define MC_SURFACE_H

#include <vgui/ISurface.h>
#include "render_cmd.h"

#include <vector>
#include <map>
#include <string>

struct stbtt_fontinfo;

//-----------------------------------------------------------------------------
// FontData - stb_truetype font information for metrics
//-----------------------------------------------------------------------------
struct FontData
{
	std::string       name;
	int               tall;
	int               weight;
	int               flags;
	std::vector<unsigned char> ttfData;
	stbtt_fontinfo   *stbFont;
	float             scale;       // stb_truetype scale for requested height
	int               ascent;
	int               descent;
	int               lineGap;
};

//-----------------------------------------------------------------------------
// TextureData - stored texture information
//-----------------------------------------------------------------------------
struct TextureData
{
	int                       id;
	int                       wide;
	int                       tall;
	std::vector<unsigned char> rgba;
	std::string               filename;
};

//-----------------------------------------------------------------------------
// McSurface - ISurface implementation for Minecraft/JNI rendering
//
//          During each frame:
//          1. Host calls SolveTraverse + PaintTraverse on root panel
//          2. VGUI2 panels call ISurface draw methods (DrawFilledRect, etc.)
//          3. McSurface captures these into m_renderCmds
//          4. Host retrieves m_renderCmds and passes to Java for NanoVG rendering
//
//          Font metrics are computed via stb_truetype on the C++ side
//          to avoid JNI round-trips during layout.
//-----------------------------------------------------------------------------
class McSurface : public vgui2::ISurface
{
public:
	McSurface();
	~McSurface();

	//------------------------------------------------------------------
	// Initialization
	//------------------------------------------------------------------
	void SetScreenSize( int wide, int tall );
	bool LoadFont( const char *fontName, const unsigned char *ttfData, int ttfLen );

	//------------------------------------------------------------------
	// Render command retrieval (called by JNI bridge after PaintTraverse)
	//------------------------------------------------------------------
	const RenderCmdList &GetRenderCmds() const { return m_renderCmds; }
	void ClearRenderCmds() { m_renderCmds.clear(); }

	//------------------------------------------------------------------
	// ISurface implementation
	//------------------------------------------------------------------

	// Lifecycle
	virtual void Shutdown() override;
	virtual void RunFrame() override;

	// Hierarchy
	virtual vgui2::VPANEL GetEmbeddedPanel() override;
	virtual void SetEmbeddedPanel( vgui2::VPANEL pPanel ) override;

	// Drawing context
	virtual void PushMakeCurrent( vgui2::VPANEL panel, bool useInsets ) override;
	virtual void PopMakeCurrent( vgui2::VPANEL panel ) override;

	// Color
	virtual void DrawSetColor( int r, int g, int b, int a ) override;
	virtual void DrawSetColor( Color col ) override;

	// Rectangles
	virtual void DrawFilledRect( int x0, int y0, int x1, int y1 ) override;
	virtual void DrawOutlinedRect( int x0, int y0, int x1, int y1 ) override;

	// Lines
	virtual void DrawLine( int x0, int y0, int x1, int y1 ) override;
	virtual void DrawPolyLine( int *px, int *py, int numPoints ) override;

	// Text
	virtual void DrawSetTextFont( vgui2::HFont font ) override;
	virtual void DrawSetTextColor( int r, int g, int b, int a ) override;
	virtual void DrawSetTextColor( Color col ) override;
	virtual void DrawSetTextPos( int x, int y ) override;
	virtual void DrawGetTextPos( int &x, int &y ) override;
	virtual void DrawPrintText( const wchar_t *text, int textLen ) override;
	virtual void DrawUnicodeChar( wchar_t wch ) override;
	virtual void DrawUnicodeCharAdd( wchar_t wch ) override;
	virtual void DrawFlushText() override;

	// HTML (not used)
	virtual vgui2::IHTML *CreateHTMLWindow( vgui2::IHTMLEvents *events, vgui2::VPANEL context ) override;
	virtual void PaintHTMLWindow( vgui2::IHTML *htmlwin ) override;
	virtual void DeleteHTMLWindow( vgui2::IHTML *htmlwin ) override;

	// Textures
	virtual void DrawSetTextureFile( int id, const char *filename, int hardwareFilter, bool forceReload ) override;
	virtual void DrawSetTextureRGBA( int id, const unsigned char *rgba, int wide, int tall, int hardwareFilter, bool forceReload ) override;
	virtual void DrawSetTexture( int id ) override;
	virtual void DrawGetTextureSize( int id, int &wide, int &tall ) override;
	virtual void DrawTexturedRect( int x0, int y0, int x1, int y1 ) override;
	virtual bool IsTextureIDValid( int id ) override;
	virtual int  CreateNewTextureID( bool procedural = false ) override;

	// Screen
	virtual void GetScreenSize( int &wide, int &tall ) override;

	// Window management (mostly no-ops for embedded use)
	virtual void SetAsTopMost( vgui2::VPANEL panel, bool state ) override;
	virtual void BringToFront( vgui2::VPANEL panel ) override;
	virtual void SetForegroundWindow( vgui2::VPANEL panel ) override;
	virtual void SetPanelVisible( vgui2::VPANEL panel, bool state ) override;
	virtual void SetMinimized( vgui2::VPANEL panel, bool state ) override;
	virtual bool IsMinimized( vgui2::VPANEL panel ) override;
	virtual void FlashWindow( vgui2::VPANEL panel, bool state ) override;
	virtual void SetTitle( vgui2::VPANEL panel, const wchar_t *title ) override;
	virtual void SetAsToolBar( vgui2::VPANEL panel, bool state ) override;

	// Popup / window
	virtual void CreatePopup( vgui2::VPANEL panel, bool minimised, bool showTaskbarIcon, bool disabled, bool mouseInput, bool kbInput ) override;
	virtual void SwapBuffers( vgui2::VPANEL panel ) override;
	virtual void Invalidate( vgui2::VPANEL panel ) override;
	virtual void SetCursor( vgui2::HCursor cursor ) override;
	virtual bool IsCursorVisible() override;
	virtual void ApplyChanges() override;
	virtual bool IsWithin( int x, int y ) override;
	virtual bool HasFocus() override;
	virtual bool SupportsFeature( SurfaceFeature_e feature ) override;

	// Panel restriction
	virtual void RestrictPaintToSinglePanel( vgui2::VPANEL panel ) override;
	virtual void SetModalPanel( vgui2::VPANEL panel ) override;
	virtual vgui2::VPANEL GetModalPanel() override;

	// Cursor lock
	virtual void UnlockCursor() override;
	virtual void LockCursor() override;
	virtual void SetTranslateExtendedKeys( bool state ) override;
	virtual vgui2::VPANEL GetTopmostPopup() override;
	virtual void SetTopLevelFocus( vgui2::VPANEL panel ) override;

	// Fonts
	virtual vgui2::HFont CreateFont() override;
	virtual bool AddGlyphSetToFont( vgui2::HFont font, const char *windowsFontName, int tall, int weight, int blur, int scanlines, int flags, int lowRange, int highRange ) override;
	virtual bool AddCustomFontFile( const char *fontFileName ) override;
	virtual int  GetFontTall( vgui2::HFont font ) override;
	virtual void GetCharABCwide( vgui2::HFont font, int ch, int &a, int &b, int &c ) override;
	virtual int  GetCharacterWidth( vgui2::HFont font, int ch ) override;
	virtual void GetTextSize( vgui2::HFont font, const wchar_t *text, int &wide, int &tall ) override;

	// Notify
	virtual vgui2::VPANEL GetNotifyPanel() override;
	virtual void SetNotifyIcon( vgui2::VPANEL context, vgui2::HTexture icon, vgui2::VPANEL panelToReceiveMessages, const char *text ) override;

	// Sound
	virtual void PlaySound( const char *fileName ) override;

	// Popup management
	virtual int  GetPopupCount() override;
	virtual vgui2::VPANEL GetPopup( int index ) override;
	virtual bool ShouldPaintChildPanel( vgui2::VPANEL childPanel ) override;
	virtual bool RecreateContext( vgui2::VPANEL panel ) override;
	virtual void AddPanel( vgui2::VPANEL panel ) override;
	virtual void ReleasePanel( vgui2::VPANEL panel ) override;
	virtual void MovePopupToFront( vgui2::VPANEL panel ) override;
	virtual void MovePopupToBack( vgui2::VPANEL panel ) override;

	// Traverse
	virtual void SolveTraverse( vgui2::VPANEL panel, bool forceApplySchemeSettings ) override;
	virtual void PaintTraverse( vgui2::VPANEL panel ) override;

	// Misc
	virtual void EnableMouseCapture( vgui2::VPANEL panel, bool state ) override;
	virtual void GetWorkspaceBounds( int &x, int &y, int &wide, int &tall ) override;
	virtual void GetAbsoluteWindowBounds( int &x, int &y, int &wide, int &tall ) override;
	virtual void GetProportionalBase( int &width, int &height ) override;
	virtual void CalculateMouseVisible() override;
	virtual bool NeedKBInput() override;
	virtual bool HasCursorPosFunctions() override;
	virtual void SurfaceGetCursorPos( int &x, int &y ) override;
	virtual void SurfaceSetCursorPos( int x, int y ) override;

	// Polygon
	virtual void DrawTexturedPolygon( vgui2::VGuiVertex *pVertices, int n ) override;
	virtual int  GetFontAscent( vgui2::HFont font, wchar_t wch ) override;

	// HTML/browser (not used)
	virtual void SetAllowHTMLJavaScript( bool state ) override;
	virtual void SetLanguage( const char *pchLang ) override;
	virtual const char *GetLanguage() override;
	virtual bool DeleteTextureByID( int id ) override;
	virtual void DrawUpdateRegionTextureBGRA( int nTextureID, int x, int y, const unsigned char *pchData, int wide, int tall ) override;
	virtual void DrawSetTextureBGRA( int id, const unsigned char *pchData, int wide, int tall ) override;
	virtual void CreateBrowser( vgui2::VPANEL panel, IHTMLResponses *pBrowser, bool bPopupWindow, const char *pchUserAgentIdentifier ) override;
	virtual void RemoveBrowser( vgui2::VPANEL panel, IHTMLResponses *pBrowser ) override;
	virtual IHTMLChromeController *AccessChromeHTMLController() override;

public:
	// These members are accessed by the non-virtual ISurface methods
	// (DrawSetAlphaMultiplier, DrawFilledRectFade, etc.) which are
	// defined in ISurface.h as non-virtual and use static_cast<McSurface*>.
	//------------------------------------------------------------------
	// Internal state
	//------------------------------------------------------------------
	RenderCmdList                m_renderCmds;

	// Current draw color
	int                          m_drawR, m_drawG, m_drawB, m_drawA;

	// Current text state
	vgui2::HFont                 m_textFont;
	int                          m_textR, m_textG, m_textB, m_textA;
	int                          m_textX, m_textY;

	// Current texture
	int                          m_currentTexture;

	// Screen dimensions
	int                          m_screenWide, m_screenTall;

	// Embedded panel (root)
	vgui2::VPANEL                m_embeddedPanel;

	// Coordinate transform stack for PushMakeCurrent/PopMakeCurrent
	struct DrawContext
	{
		int orgX, orgY;
		int clipX0, clipY0, clipX1, clipY1;
	};
	std::vector<DrawContext>      m_drawContextStack;

	// Font storage
	std::vector<FontData>        m_fonts;
	std::map<std::string, std::vector<unsigned char>> m_ttfFiles; // name -> ttf data

	// Texture storage
	std::map<int, TextureData>   m_textures;
	int                          m_nextTextureId;

	// Popup list
	std::vector<vgui2::VPANEL>   m_popups;

	// Modal panel
	vgui2::VPANEL                m_modalPanel;

	// Cursor position
	int                          m_cursorX, m_cursorY;

	// Alpha multiplier
	float                        m_alphaMultiplier;

	// Language
	std::string                  m_language;

	//------------------------------------------------------------------
	// Helper methods
	//------------------------------------------------------------------
	void TranslateToScreen( int &x, int &y );
	void EmitCmd( const RenderCmd &cmd );
	FontData *GetFontData( vgui2::HFont font );
};

#endif // MC_SURFACE_H
