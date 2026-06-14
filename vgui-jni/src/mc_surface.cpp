//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: McSurface - ISurface implementation for Minecraft/JNI.
//          Captures draw calls into RenderCmd objects.
//          Uses stb_truetype for font metrics.
//
// $NoKeywords: $
//=============================================================================//

#define STB_TRUETYPE_IMPLEMENTATION
#include "stb_truetype.h"

#include "mc_surface.h"
#include <vgui/IPanel.h>
#include <vgui/IVGUI.h>
#include <vgui_controls/Controls.h>
#include <cstring>
#include <cstdio>
#include <cwchar>

using namespace vgui2;

//-----------------------------------------------------------------------------
// Construction/destruction
//-----------------------------------------------------------------------------
McSurface::McSurface()
	: m_drawR(255), m_drawG(255), m_drawB(255), m_drawA(255)
	, m_textFont(0)
	, m_textR(255), m_textG(255), m_textB(255), m_textA(255)
	, m_textX(0), m_textY(0)
	, m_currentTexture(0)
	, m_screenWide(640), m_screenTall(480)
	, m_embeddedPanel(0)
	, m_nextTextureId(1)
	, m_modalPanel(0)
	, m_cursorX(0), m_cursorY(0)
	, m_alphaMultiplier(1.0f)
	, m_language("english")
{
}

McSurface::~McSurface()
{
	for ( auto &fd : m_fonts )
	{
		if ( fd.stbFont )
		{
			delete fd.stbFont;
			fd.stbFont = nullptr;
		}
	}
}

//-----------------------------------------------------------------------------
// Initialization
//-----------------------------------------------------------------------------
void McSurface::SetScreenSize( int wide, int tall )
{
	m_screenWide = wide;
	m_screenTall = tall;
}

bool McSurface::LoadFont( const char *fontName, const unsigned char *ttfData, int ttfLen )
{
	std::vector<unsigned char> data( ttfData, ttfData + ttfLen );
	m_ttfFiles[fontName] = std::move( data );
	return true;
}

//-----------------------------------------------------------------------------
// Helpers
//-----------------------------------------------------------------------------
void McSurface::TranslateToScreen( int &x, int &y )
{
	if ( !m_drawContextStack.empty() )
	{
		x += m_drawContextStack.back().orgX;
		y += m_drawContextStack.back().orgY;
	}
}

void McSurface::EmitCmd( const RenderCmd &cmd )
{
	m_renderCmds.push_back( cmd );
}

FontData *McSurface::GetFontData( HFont font )
{
	int idx = (int)font - 1;
	if ( idx >= 0 && idx < (int)m_fonts.size() )
		return &m_fonts[idx];
	return nullptr;
}

//-----------------------------------------------------------------------------
// Lifecycle
//-----------------------------------------------------------------------------
void McSurface::Shutdown() {}
void McSurface::RunFrame() {}

//-----------------------------------------------------------------------------
// Hierarchy
//-----------------------------------------------------------------------------
VPANEL McSurface::GetEmbeddedPanel() { return m_embeddedPanel; }
void McSurface::SetEmbeddedPanel( VPANEL pPanel ) { m_embeddedPanel = pPanel; }

//-----------------------------------------------------------------------------
// Drawing context - coordinate transform stack
//-----------------------------------------------------------------------------
void McSurface::PushMakeCurrent( VPANEL panel, bool useInsets )
{
	DrawContext ctx;

	int absX, absY, absX1, absY1;
	ipanel()->GetAbsPos( panel, absX, absY );

	int inTop = 0, inLeft = 0, inRight = 0, inBottom = 0;
	if ( useInsets )
		ipanel()->GetInset( panel, inTop, inLeft, inRight, inBottom );

	ctx.orgX = absX + inLeft;
	ctx.orgY = absY + inTop;

	// Clip rect
	int clipX0, clipY0, clipX1, clipY1;
	ipanel()->GetClipRect( panel, clipX0, clipY0, clipX1, clipY1 );
	ctx.clipX0 = clipX0;
	ctx.clipY0 = clipY0;
	ctx.clipX1 = clipX1;
	ctx.clipY1 = clipY1;

	m_drawContextStack.push_back( ctx );

	// Emit scissor start
	RenderCmd cmd = {};
	cmd.type = CMD_SCISSOR_START;
	cmd.x = (float)clipX0;
	cmd.y = (float)clipY0;
	cmd.w = (float)( clipX1 - clipX0 );
	cmd.h = (float)( clipY1 - clipY0 );
	EmitCmd( cmd );
}

void McSurface::PopMakeCurrent( VPANEL panel )
{
	if ( !m_drawContextStack.empty() )
		m_drawContextStack.pop_back();

	RenderCmd cmd = {};
	cmd.type = CMD_SCISSOR_END;
	EmitCmd( cmd );
}

//-----------------------------------------------------------------------------
// Color
//-----------------------------------------------------------------------------
void McSurface::DrawSetColor( int r, int g, int b, int a )
{
	m_drawR = r; m_drawG = g; m_drawB = b;
	m_drawA = (int)( a * m_alphaMultiplier );
}

void McSurface::DrawSetColor( Color col )
{
	DrawSetColor( col[0], col[1], col[2], col[3] );
}

//-----------------------------------------------------------------------------
// Rectangles
//-----------------------------------------------------------------------------
void McSurface::DrawFilledRect( int x0, int y0, int x1, int y1 )
{
	int sx0 = x0, sy0 = y0;
	TranslateToScreen( sx0, sy0 );
	int sx1 = x1, sy1 = y1;
	TranslateToScreen( sx1, sy1 );

	RenderCmd cmd = {};
	cmd.type = CMD_RECTANGLE;
	cmd.x = (float)sx0;
	cmd.y = (float)sy0;
	cmd.w = (float)( sx1 - sx0 );
	cmd.h = (float)( sy1 - sy0 );
	cmd.r = m_drawR / 255.0f;
	cmd.g = m_drawG / 255.0f;
	cmd.b = m_drawB / 255.0f;
	cmd.a = m_drawA / 255.0f;
	EmitCmd( cmd );
}

void McSurface::DrawOutlinedRect( int x0, int y0, int x1, int y1 )
{
	int sx0 = x0, sy0 = y0;
	TranslateToScreen( sx0, sy0 );
	int sx1 = x1, sy1 = y1;
	TranslateToScreen( sx1, sy1 );

	RenderCmd cmd = {};
	cmd.type = CMD_BORDER;
	cmd.x = (float)sx0;
	cmd.y = (float)sy0;
	cmd.w = (float)( sx1 - sx0 );
	cmd.h = (float)( sy1 - sy0 );
	cmd.r = m_drawR / 255.0f;
	cmd.g = m_drawG / 255.0f;
	cmd.b = m_drawB / 255.0f;
	cmd.a = m_drawA / 255.0f;
	cmd.borderW = 1.0f;
	EmitCmd( cmd );
}

//-----------------------------------------------------------------------------
// Lines
//-----------------------------------------------------------------------------
void McSurface::DrawLine( int x0, int y0, int x1, int y1 )
{
	int sx0 = x0, sy0 = y0, sx1 = x1, sy1 = y1;
	TranslateToScreen( sx0, sy0 );
	TranslateToScreen( sx1, sy1 );

	RenderCmd cmd = {};
	cmd.type = CMD_LINE;
	cmd.x = (float)sx0;
	cmd.y = (float)sy0;
	cmd.w = (float)sx1; // line endpoint x stored in w
	cmd.h = (float)sy1; // line endpoint y stored in h
	cmd.r = m_drawR / 255.0f;
	cmd.g = m_drawG / 255.0f;
	cmd.b = m_drawB / 255.0f;
	cmd.a = m_drawA / 255.0f;
	EmitCmd( cmd );
}

void McSurface::DrawPolyLine( int *px, int *py, int numPoints )
{
	for ( int i = 0; i < numPoints - 1; i++ )
		DrawLine( px[i], py[i], px[i + 1], py[i + 1] );
}

//-----------------------------------------------------------------------------
// Text
//-----------------------------------------------------------------------------
void McSurface::DrawSetTextFont( HFont font ) { m_textFont = font; }

void McSurface::DrawSetTextColor( int r, int g, int b, int a )
{
	m_textR = r; m_textG = g; m_textB = b;
	m_textA = (int)( a * m_alphaMultiplier );
}

void McSurface::DrawSetTextColor( Color col )
{
	DrawSetTextColor( col[0], col[1], col[2], col[3] );
}

void McSurface::DrawSetTextPos( int x, int y )
{
	m_textX = x; m_textY = y;
}

void McSurface::DrawGetTextPos( int &x, int &y )
{
	x = m_textX; y = m_textY;
}

void McSurface::DrawPrintText( const wchar_t *text, int textLen )
{
	if ( !text || textLen <= 0 )
		return;

	int sx = m_textX, sy = m_textY;
	TranslateToScreen( sx, sy );

	FontData *fd = GetFontData( m_textFont );

	RenderCmd cmd = {};
	cmd.type = CMD_TEXT;
	cmd.x = (float)sx;
	cmd.y = (float)sy;
	cmd.r = m_textR / 255.0f;
	cmd.g = m_textG / 255.0f;
	cmd.b = m_textB / 255.0f;
	cmd.a = m_textA / 255.0f;
	cmd.text = std::wstring( text, textLen );
	cmd.fontId = (int)m_textFont;
	cmd.fontSz = fd ? fd->tall : 12;
	cmd.lineH = fd ? ( fd->ascent - fd->descent + fd->lineGap ) : 14;

	// Calculate text width for bounding box
	int tw = 0, th = 0;
	if ( fd )
		GetTextSize( m_textFont, text, tw, th );
	cmd.w = (float)tw;
	cmd.h = (float)( fd ? fd->tall : 14 );

	EmitCmd( cmd );

	// Advance text position
	m_textX += tw;
}

void McSurface::DrawUnicodeChar( wchar_t wch )
{
	wchar_t buf[2] = { wch, 0 };
	DrawPrintText( buf, 1 );
}

void McSurface::DrawUnicodeCharAdd( wchar_t wch )
{
	DrawUnicodeChar( wch );
}

void McSurface::DrawFlushText() {}

//-----------------------------------------------------------------------------
// HTML (not supported)
//-----------------------------------------------------------------------------
IHTML *McSurface::CreateHTMLWindow( IHTMLEvents *, VPANEL ) { return nullptr; }
void McSurface::PaintHTMLWindow( IHTML * ) {}
void McSurface::DeleteHTMLWindow( IHTML * ) {}

//-----------------------------------------------------------------------------
// Textures
//-----------------------------------------------------------------------------
void McSurface::DrawSetTextureFile( int id, const char *filename, int, bool )
{
	m_textures[id].filename = filename ? filename : "";
	m_textures[id].id = id;
}

void McSurface::DrawSetTextureRGBA( int id, const unsigned char *rgba, int wide, int tall, int, bool )
{
	TextureData &tex = m_textures[id];
	tex.id = id;
	tex.wide = wide;
	tex.tall = tall;
	tex.rgba.assign( rgba, rgba + wide * tall * 4 );
}

void McSurface::DrawSetTexture( int id ) { m_currentTexture = id; }

void McSurface::DrawGetTextureSize( int id, int &wide, int &tall )
{
	auto it = m_textures.find( id );
	if ( it != m_textures.end() )
	{
		wide = it->second.wide;
		tall = it->second.tall;
	}
	else
	{
		wide = tall = 0;
	}
}

void McSurface::DrawTexturedRect( int x0, int y0, int x1, int y1 )
{
	int sx0 = x0, sy0 = y0, sx1 = x1, sy1 = y1;
	TranslateToScreen( sx0, sy0 );
	TranslateToScreen( sx1, sy1 );

	RenderCmd cmd = {};
	cmd.type = CMD_TEXTURED_RECT;
	cmd.x = (float)sx0;
	cmd.y = (float)sy0;
	cmd.w = (float)( sx1 - sx0 );
	cmd.h = (float)( sy1 - sy0 );
	cmd.r = m_drawR / 255.0f;
	cmd.g = m_drawG / 255.0f;
	cmd.b = m_drawB / 255.0f;
	cmd.a = m_drawA / 255.0f;
	cmd.imgId = m_currentTexture;
	EmitCmd( cmd );
}

bool McSurface::IsTextureIDValid( int id )
{
	return m_textures.find( id ) != m_textures.end();
}

int McSurface::CreateNewTextureID( bool )
{
	return m_nextTextureId++;
}

//-----------------------------------------------------------------------------
// Screen
//-----------------------------------------------------------------------------
void McSurface::GetScreenSize( int &wide, int &tall )
{
	wide = m_screenWide;
	tall = m_screenTall;
}

//-----------------------------------------------------------------------------
// Window management - mostly no-ops for embedded surface
//-----------------------------------------------------------------------------
void McSurface::SetAsTopMost( VPANEL, bool ) {}
void McSurface::BringToFront( VPANEL ) {}
void McSurface::SetForegroundWindow( VPANEL ) {}
void McSurface::SetPanelVisible( VPANEL, bool ) {}
void McSurface::SetMinimized( VPANEL, bool ) {}
bool McSurface::IsMinimized( VPANEL ) { return false; }
void McSurface::FlashWindow( VPANEL, bool ) {}
void McSurface::SetTitle( VPANEL, const wchar_t * ) {}
void McSurface::SetAsToolBar( VPANEL, bool ) {}
void McSurface::CreatePopup( VPANEL panel, bool, bool, bool, bool, bool )
{
	m_popups.push_back( panel );
}
void McSurface::SwapBuffers( VPANEL ) {}
void McSurface::Invalidate( VPANEL ) {}
void McSurface::SetCursor( HCursor ) {}
bool McSurface::IsCursorVisible() { return true; }
void McSurface::ApplyChanges() {}
bool McSurface::IsWithin( int, int ) { return true; }
bool McSurface::HasFocus() { return true; }

bool McSurface::SupportsFeature( SurfaceFeature_e feature )
{
	switch ( feature )
	{
	case ANTIALIASED_FONTS:
	case DROPSHADOW_FONTS:
		return true;
	default:
		return false;
	}
}

void McSurface::RestrictPaintToSinglePanel( VPANEL ) {}
void McSurface::SetModalPanel( VPANEL panel ) { m_modalPanel = panel; }
VPANEL McSurface::GetModalPanel() { return m_modalPanel; }
void McSurface::UnlockCursor() {}
void McSurface::LockCursor() {}
void McSurface::SetTranslateExtendedKeys( bool ) {}

VPANEL McSurface::GetTopmostPopup()
{
	return m_popups.empty() ? 0 : m_popups.back();
}

void McSurface::SetTopLevelFocus( VPANEL ) {}

//-----------------------------------------------------------------------------
// Fonts - stb_truetype backed
//-----------------------------------------------------------------------------
HFont McSurface::CreateFont()
{
	m_fonts.push_back( FontData() );
	return (HFont)m_fonts.size(); // 1-based handle
}

bool McSurface::AddGlyphSetToFont( HFont font, const char *windowsFontName, int tall, int weight, int blur, int scanlines, int flags, int lowRange, int highRange )
{
	FontData *fd = GetFontData( font );
	if ( !fd )
		return false;

	fd->name = windowsFontName ? windowsFontName : "Default";
	fd->tall = tall;
	fd->weight = weight;
	fd->flags = flags;

	// Find TTF data for this font name
	auto it = m_ttfFiles.find( fd->name );
	if ( it == m_ttfFiles.end() )
	{
		// Try case-insensitive
		for ( auto &pair : m_ttfFiles )
		{
			if ( strcasecmp( pair.first.c_str(), fd->name.c_str() ) == 0 )
			{
				it = m_ttfFiles.find( pair.first );
				break;
			}
		}
	}

	// Fallback: use first loaded font
	if ( it == m_ttfFiles.end() && !m_ttfFiles.empty() )
		it = m_ttfFiles.begin();

	if ( it != m_ttfFiles.end() )
	{
		fd->ttfData = it->second;
		fd->stbFont = new stbtt_fontinfo();

		if ( stbtt_InitFont( fd->stbFont, fd->ttfData.data(), stbtt_GetFontOffsetForIndex( fd->ttfData.data(), 0 ) ) )
		{
			fd->scale = stbtt_ScaleForPixelHeight( fd->stbFont, (float)tall );

			int ascent, descent, lineGap;
			stbtt_GetFontVMetrics( fd->stbFont, &ascent, &descent, &lineGap );

			fd->ascent = (int)( ascent * fd->scale );
			fd->descent = (int)( descent * fd->scale );
			fd->lineGap = (int)( lineGap * fd->scale );

			return true;
		}
		else
		{
			delete fd->stbFont;
			fd->stbFont = nullptr;
		}
	}

	// No TTF data available - use approximate metrics
	fd->ascent = tall;
	fd->descent = -(tall / 4);
	fd->lineGap = tall / 10;

	return true;
}

bool McSurface::AddCustomFontFile( const char * ) { return true; }

int McSurface::GetFontTall( HFont font )
{
	FontData *fd = GetFontData( font );
	return fd ? fd->tall : 12;
}

void McSurface::GetCharABCwide( HFont font, int ch, int &a, int &b, int &c )
{
	FontData *fd = GetFontData( font );
	if ( fd && fd->stbFont )
	{
		int advW, lsb;
		stbtt_GetCodepointHMetrics( fd->stbFont, ch, &advW, &lsb );
		a = (int)( lsb * fd->scale );
		b = (int)( advW * fd->scale ) - a;
		c = 0;
	}
	else
	{
		// Approximate: ~0.6 * height per character
		a = 0;
		b = fd ? (int)( fd->tall * 0.6f ) : 8;
		c = 0;
	}
}

int McSurface::GetCharacterWidth( HFont font, int ch )
{
	int a, b, c;
	GetCharABCwide( font, ch, a, b, c );
	return a + b + c;
}

void McSurface::GetTextSize( HFont font, const wchar_t *text, int &wide, int &tall )
{
	wide = 0;
	tall = 0;

	if ( !text )
		return;

	FontData *fd = GetFontData( font );
	tall = fd ? fd->tall : 12;

	int lineWide = 0;
	int lines = 1;
	int len = (int)wcslen( text );

	for ( int i = 0; i < len; i++ )
	{
		if ( text[i] == L'\n' )
		{
			if ( lineWide > wide )
				wide = lineWide;
			lineWide = 0;
			lines++;
			continue;
		}

		int a, b, c;
		GetCharABCwide( font, text[i], a, b, c );
		lineWide += a + b + c;
	}

	if ( lineWide > wide )
		wide = lineWide;

	tall = lines * tall;
}

//-----------------------------------------------------------------------------
// Notify
//-----------------------------------------------------------------------------
VPANEL McSurface::GetNotifyPanel() { return 0; }
void McSurface::SetNotifyIcon( VPANEL, HTexture, VPANEL, const char * ) {}

//-----------------------------------------------------------------------------
// Sound
//-----------------------------------------------------------------------------
void McSurface::PlaySound( const char * ) {}

//-----------------------------------------------------------------------------
// Popup management
//-----------------------------------------------------------------------------
int McSurface::GetPopupCount() { return (int)m_popups.size(); }

VPANEL McSurface::GetPopup( int index )
{
	if ( index >= 0 && index < (int)m_popups.size() )
		return m_popups[index];
	return 0;
}

bool McSurface::ShouldPaintChildPanel( VPANEL ) { return true; }
bool McSurface::RecreateContext( VPANEL ) { return true; }
void McSurface::AddPanel( VPANEL ) {}
void McSurface::ReleasePanel( VPANEL ) {}

void McSurface::MovePopupToFront( VPANEL panel )
{
	for ( auto it = m_popups.begin(); it != m_popups.end(); ++it )
	{
		if ( *it == panel )
		{
			m_popups.erase( it );
			m_popups.push_back( panel );
			return;
		}
	}
}

void McSurface::MovePopupToBack( VPANEL panel )
{
	for ( auto it = m_popups.begin(); it != m_popups.end(); ++it )
	{
		if ( *it == panel )
		{
			m_popups.erase( it );
			m_popups.insert( m_popups.begin(), panel );
			return;
		}
	}
}

//-----------------------------------------------------------------------------
// Traverse - delegates to VGUI2 panel system
//-----------------------------------------------------------------------------
void McSurface::SolveTraverse( VPANEL panel, bool forceApplySchemeSettings )
{
	// Apply scheme settings and layout before solving
	ipanel()->PerformApplySchemeSettings( panel );
	ipanel()->Solve( panel );

	int childCount = ipanel()->GetChildCount( panel );
	for ( int i = 0; i < childCount; i++ )
	{
		VPANEL child = ipanel()->GetChild( panel, i );
		if ( ipanel()->IsVisible( child ) )
		{
			SolveTraverse( child, forceApplySchemeSettings );
		}
	}
}

void McSurface::PaintTraverse( VPANEL panel )
{
	if ( !ipanel()->IsVisible( panel ) )
		return;

	// This is called both as top-level entry point and from within
	// panel Paint() methods (e.g. ListPanel renders cell panels).
	// Just delegate to ipanel which handles the full recursive traverse.
	ipanel()->PaintTraverse( panel, true, true );
}


//-----------------------------------------------------------------------------
// Misc
//-----------------------------------------------------------------------------
void McSurface::EnableMouseCapture( VPANEL, bool ) {}

void McSurface::GetWorkspaceBounds( int &x, int &y, int &wide, int &tall )
{
	x = y = 0;
	wide = m_screenWide;
	tall = m_screenTall;
}

void McSurface::GetAbsoluteWindowBounds( int &x, int &y, int &wide, int &tall )
{
	x = y = 0;
	wide = m_screenWide;
	tall = m_screenTall;
}

void McSurface::GetProportionalBase( int &width, int &height )
{
	width = 640;
	height = 480;
}

void McSurface::CalculateMouseVisible() {}
bool McSurface::NeedKBInput() { return true; }
bool McSurface::HasCursorPosFunctions() { return true; }

void McSurface::SurfaceGetCursorPos( int &x, int &y )
{
	x = m_cursorX;
	y = m_cursorY;
}

void McSurface::SurfaceSetCursorPos( int x, int y )
{
	m_cursorX = x;
	m_cursorY = y;
}

//-----------------------------------------------------------------------------
// Polygon (approximate with triangulated filled rects)
//-----------------------------------------------------------------------------
void McSurface::DrawTexturedPolygon( VGuiVertex *pVertices, int n )
{
	// For now, draw as an outlined polygon using lines
	if ( n < 2 )
		return;

	for ( int i = 0; i < n; i++ )
	{
		int next = ( i + 1 ) % n;
		DrawLine( pVertices[i].x, pVertices[i].y, pVertices[next].x, pVertices[next].y );
	}
}

int McSurface::GetFontAscent( HFont font, wchar_t )
{
	FontData *fd = GetFontData( font );
	return fd ? fd->ascent : 10;
}

//-----------------------------------------------------------------------------
// HTML/browser (not supported in Minecraft)
//-----------------------------------------------------------------------------
void McSurface::SetAllowHTMLJavaScript( bool ) {}
void McSurface::SetLanguage( const char *pchLang ) { m_language = pchLang ? pchLang : "english"; }
const char *McSurface::GetLanguage() { return m_language.c_str(); }
bool McSurface::DeleteTextureByID( int id ) { m_textures.erase( id ); return true; }
void McSurface::DrawUpdateRegionTextureBGRA( int, int, int, const unsigned char *, int, int ) {}
void McSurface::DrawSetTextureBGRA( int, const unsigned char *, int, int ) {}
void McSurface::CreateBrowser( VPANEL, IHTMLResponses *, bool, const char * ) {}
void McSurface::RemoveBrowser( VPANEL, IHTMLResponses * ) {}
IHTMLChromeController *McSurface::AccessChromeHTMLController() { return nullptr; }

//-----------------------------------------------------------------------------
// Non-virtual ISurface methods (defined in ISurface.h as non-virtual)
// These are called directly by some VGUI2 code
//-----------------------------------------------------------------------------
// Alpha multiplier - affects all subsequent draw calls
void ISurface::DrawSetAlphaMultiplier( float alpha )
{
	// Stored per-surface - access via static cast
	static_cast<McSurface*>( this )->m_alphaMultiplier = alpha;
}

float ISurface::DrawGetAlphaMultiplier( void )
{
	return static_cast<McSurface*>( this )->m_alphaMultiplier;
}

void ISurface::DrawFilledRectFade( int x0, int y0, int x1, int y1, unsigned int alpha0, unsigned int alpha1, bool bHorizontal )
{
	// Draw as regular filled rect with averaged alpha
	int avgAlpha = ( alpha0 + alpha1 ) / 2;
	auto *self = static_cast<McSurface*>( this );
	int oldA = self->m_drawA;
	self->m_drawA = (int)( avgAlpha * self->m_alphaMultiplier );
	self->DrawFilledRect( x0, y0, x1, y1 );
	self->m_drawA = oldA;
}

const char *ISurface::GetResolutionKey( void ) const { return ""; }
bool ISurface::DrawGetTextureFile( int, char *, int ) { return false; }
int ISurface::DrawGetTextureId( char const * ) { return 0; }
void ISurface::DrawTexturedPolygon( int, Vertex_t * ) {}
void ISurface::DrawTexturedSubRect( int, int, int, int, float, float, float, float ) {}
IImage *ISurface::GetIconImageForFullPath( char const * ) { return nullptr; }
void ISurface::SetBlendEnabled( bool ) {}
void ISurface::DumpFontTextures( void ) {}

int ISurface::GetCharWidth( HFont font, wchar_t ch )
{
	return static_cast<McSurface*>( this )->GetCharacterWidth( font, ch );
}

void ISurface::DrawSetTextureRGB( int id, const unsigned char *rgb, int wide, int tall, int hw, bool reload )
{
	// Convert RGB to RGBA
	std::vector<unsigned char> rgba( wide * tall * 4 );
	for ( int i = 0; i < wide * tall; i++ )
	{
		rgba[i * 4 + 0] = rgb[i * 3 + 0];
		rgba[i * 4 + 1] = rgb[i * 3 + 1];
		rgba[i * 4 + 2] = rgb[i * 3 + 2];
		rgba[i * 4 + 3] = 255;
	}
	static_cast<McSurface*>( this )->DrawSetTextureRGBA( id, rgba.data(), wide, tall, hw, reload );
}

void ISurface::DrawSetTextureBGR( int, const unsigned char *, int, int, int, bool ) {}
void ISurface::DrawSetTextureBGRA( int, const unsigned char *, int, int, int, bool ) {}
void ISurface::DrawUpdateRegionTextureRGB( int, int, int, const unsigned char *, int, int ) {}
void ISurface::DrawUpdateRegionTextureRGBA( int, int, int, const unsigned char *, int, int ) {}
void ISurface::DrawUpdateRegionTextureBGR( int, int, int, const unsigned char *, int, int ) {}
