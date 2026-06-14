//========= Copyright Valve Corporation, All rights reserved. ============//
//
// Purpose: JNI bridge between Java/Minecraft and VGUI2.
//          Implements the native methods declared in UiBridge.java.
//          Initializes full VGUI2 with McSurface, creates server browser.
//
// $NoKeywords: $
//=============================================================================//

#include <jni.h>
#include <cstring>
#include <cstdio>
#include <cwchar>

#include "mc_surface.h"
#include "render_cmd.h"

#include <vgui/IVGUI.h>
#include <vgui/IPanel.h>
#include <vgui/IScheme.h>
#include <vgui/ILocalize.h>
#include <vgui/IInputInternal.h>
#include <vgui/ISystem.h>
#include <vgui_controls/Controls.h>
#include <vgui_controls/Frame.h>
#include <vgui_controls/Label.h>
#include <vgui_controls/Button.h>
#include <vgui_controls/ListPanel.h>
#include <vgui_controls/PropertySheet.h>
#include <vgui_controls/EditablePanel.h>
#include <vgui_controls/TextEntry.h>
#include <vgui_controls/ComboBox.h>
#include <vgui_controls/CheckButton.h>
#include <vgui_controls/ProgressBar.h>
#include <vgui_controls/Panel.h>

#include <interface.h>
#include <tier1/KeyValues.h>
#include <filesystem.h>

// Global filesystem pointer (defined in interface_static.cpp)
extern IBaseFileSystem *g_pFullFileSystem;

//-----------------------------------------------------------------------------
// McSurface interface registration
//          This registers McSurface so CreateInterface can find it.
//-----------------------------------------------------------------------------
static McSurface *s_pMcSurface = nullptr;

static void *CreateMcSurface()
{
	return static_cast<vgui2::ISurface *>( s_pMcSurface );
}

static InterfaceReg s_McSurfaceReg( CreateMcSurface, VGUI_SURFACE_INTERFACE_VERSION );

//-----------------------------------------------------------------------------
// Embedded font data
//-----------------------------------------------------------------------------
static std::vector<unsigned char> s_fontData;

//-----------------------------------------------------------------------------
// VguiInstance - holds all VGUI2 state for one session
//-----------------------------------------------------------------------------
struct VguiInstance
{
	McSurface           *surface;
	vgui2::VPANEL        rootPanel;
	vgui2::Frame        *serverBrowser;
	vgui2::ListPanel    *serverList;
	vgui2::ProgressBar  *progressBar;
	bool                 initialized;
	int                  screenW, screenH;
};

//-----------------------------------------------------------------------------
// CreateServerBrowser - builds the CS 1.6 style server browser UI
//-----------------------------------------------------------------------------
static void CreateServerBrowser( VguiInstance *inst )
{
	using namespace vgui2;

	int w = inst->screenW;
	int h = inst->screenH;

	// Center the browser, 80% of screen
	int bw = (int)( w * 0.8f );
	int bh = (int)( h * 0.8f );
	int bx = ( w - bw ) / 2;
	int by = ( h - bh ) / 2;

	// Main frame - we'll set parent via SetParent after creation
	Frame *frame = new Frame( NULL, "ServerBrowser" );
	frame->SetParent( surface()->GetEmbeddedPanel() );
	frame->SetTitle( "Servers", true );
	frame->SetBounds( bx, by, bw, bh );
	frame->SetSizeable( true );
	frame->SetMoveable( true );
	frame->SetVisible( true );
	inst->serverBrowser = frame;

	// Server list
	ListPanel *list = new ListPanel( frame, "ServerList" );
	list->AddColumnHeader( 0, "name", "Server Name", 250, ListPanel::COLUMN_RESIZEWITHWINDOW );
	list->AddColumnHeader( 1, "map", "Map", 100, 0 );
	list->AddColumnHeader( 2, "players", "Players", 70, 0 );
	list->AddColumnHeader( 3, "ping", "Latency", 60, 0 );
	list->AddColumnHeader( 4, "tags", "Tags", 100, 0 );
	list->SetBounds( 8, 60, bw - 16, bh - 130 );
	list->SetVisible( true );
	inst->serverList = list;

	// Add fake server data
	struct ServerInfo { const char *name; const char *map; const char *players; const char *ping; const char *tags; };
	ServerInfo servers[] = {
		{ "de_dust2 24/7 | FastDL",     "de_dust2",   "18/32",  "25",  "classic" },
		{ "AWP Only | Headshot",        "awp_map",    "14/20",  "42",  "awp" },
		{ "GunGame Arena #1",           "gg_simpsons","24/32",  "31",  "gungame" },
		{ "Surf | RPG | Timer",         "surf_mesa",  "8/24",   "55",  "surf" },
		{ "Classic Competitive",        "de_inferno", "10/10",  "18",  "competitive" },
		{ "Zombie Mod | FastDL",        "zm_lila",    "28/32",  "37",  "zombie" },
		{ "Deathmatch FFA",             "de_nuke",    "16/24",  "22",  "dm" },
		{ "Jailbreak v3.0",             "jb_prison",  "20/32",  "44",  "jailbreak" },
		{ "KZ | Climb | Timer",         "kz_bhop",    "6/20",   "29",  "kz" },
		{ "Public | de_dust2",          "de_dust2",   "22/32",  "15",  "public" },
		{ "Retakes | Competitive",      "de_mirage",  "9/10",   "20",  "retake" },
		{ "Hide and Seek",              "cs_office",  "12/24",  "38",  "hns" },
	};

	for ( int i = 0; i < 12; i++ )
	{
		KeyValues *kv = new KeyValues( "server" );
		kv->SetString( "name", servers[i].name );
		kv->SetString( "map", servers[i].map );
		kv->SetString( "players", servers[i].players );
		kv->SetString( "ping", servers[i].ping );
		kv->SetString( "tags", servers[i].tags );
		list->AddItem( kv, 0, false, false );
		kv->deleteThis();
	}

	// Bottom buttons
	int btnY = bh - 60;
	int btnW = 90;
	int btnH = 24;

	Button *btnConnect = new Button( frame, "Connect", "Connect" );
	btnConnect->SetBounds( 8, btnY, btnW, btnH );

	Button *btnRefresh = new Button( frame, "Refresh", "Refresh All" );
	btnRefresh->SetBounds( 8 + btnW + 8, btnY, btnW + 20, btnH );

	Button *btnAddServer = new Button( frame, "AddServer", "Add Server..." );
	btnAddServer->SetBounds( 8 + ( btnW + 8 ) * 2 + 20, btnY, btnW + 20, btnH );

	// Progress bar
	ProgressBar *progress = new ProgressBar( frame, "Progress" );
	progress->SetBounds( 8, btnY + btnH + 4, bw - 16, 12 );
	progress->SetProgress( 0.75f );
	inst->progressBar = progress;

	// Make the frame the root panel's child
	// The frame will handle its own painting through ISurface
}

//-----------------------------------------------------------------------------
// JNI function implementations
//-----------------------------------------------------------------------------
extern "C" {

JNIEXPORT jlong JNICALL Java_club_pindour_ui_UiBridge_nativeInit(
	JNIEnv *env, jclass, jint width, jint height )
{

	VguiInstance *inst = new VguiInstance();
	memset( inst, 0, sizeof( *inst ) );
	inst->screenW = width;
	inst->screenH = height;

	// Create McSurface and register it
	inst->surface = new McSurface();
	inst->surface->SetScreenSize( width, height );
	s_pMcSurface = inst->surface;

	// Load Tahoma font from disk for stb_truetype metrics
	// The font file is extracted from the JAR to a temp directory by Java
	// For now, try loading from a few common locations
	{
		const char *fontPaths[] = {
			"src/main/resources/fonts/tahoma.ttf",
			"fonts/tahoma.ttf",
			"/home/user/.cache/camoufox/fonts/windows/tahoma.ttf",
			nullptr
		};

		for ( int i = 0; fontPaths[i]; i++ )
		{
			FILE *f = fopen( fontPaths[i], "rb" );
			if ( f )
			{
				fseek( f, 0, SEEK_END );
				long len = ftell( f );
				fseek( f, 0, SEEK_SET );
				s_fontData.resize( len );
				fread( s_fontData.data(), 1, len, f );
				fclose( f );
				inst->surface->LoadFont( "Tahoma", s_fontData.data(), (int)s_fontData.size() );
				fprintf( stderr, "[VGUI2] Loaded Tahoma font from %s (%ld bytes)\n", fontPaths[i], len );
				break;
			}
		}

		if ( s_fontData.empty() )
			fprintf( stderr, "[VGUI2] WARNING: Could not load Tahoma font for metrics\n" );
	}

	// Initialize VGUI2 controls
	// CreateInterface is our factory - it finds all EXPOSE_SINGLE_INTERFACE registrations
	CreateInterfaceFn factory = CreateInterface;

	// Debug: Walk entire interface registration list
	{
		fprintf( stderr, "[VGUI2] Registered interfaces:\n" ); fflush( stderr );
		for ( InterfaceReg *p = InterfaceReg::s_pInterfaceRegs; p; p = p->m_pNext )
		{
			fprintf( stderr, "[VGUI2]   '%s' -> ", p->m_pName ); fflush( stderr );
			void *iface = p->m_CreateFn();
			fprintf( stderr, "%p\n", iface ); fflush( stderr );
		}
	}

	fprintf( stderr, "[VGUI2] Calling VGuiControls_Init...\n" ); fflush( stderr );
	bool ok = vgui2::VGuiControls_Init( "VGUI2", &factory, 1 );
	fprintf( stderr, "[VGUI2] VGuiControls_Init returned %s\n", ok ? "true" : "false" );

	if ( ok )
	{
		fprintf( stderr, "[VGUI2] Calling ivgui()->Init...\n" );
		vgui2::ivgui()->Init( &factory, 1 );
		vgui2::ivgui()->Start();
		fprintf( stderr, "[VGUI2] VGUI started successfully\n" );
		fflush( stderr );

		// Load scheme - debug each step
		fprintf( stderr, "[VGUI2] Testing filesystem...\n" ); fflush( stderr );
		{
			// Test filesystem directly
			IFileSystem *fs = (IFileSystem *)factory( FILESYSTEM_INTERFACE_VERSION, nullptr );
			fprintf( stderr, "[VGUI2] Filesystem: %p\n", fs ); fflush( stderr );
			if ( fs )
			{
				bool exists = fs->FileExists( "resource/SourceScheme.res" );
				fprintf( stderr, "[VGUI2] File exists: %s\n", exists ? "yes" : "no" ); fflush( stderr );

				FileHandle_t fh = fs->Open( "resource/SourceScheme.res", "rb", nullptr );
				fprintf( stderr, "[VGUI2] File handle: %p\n", fh ); fflush( stderr );
				if ( fh )
				{
					unsigned sz = fs->Size( fh );
					fprintf( stderr, "[VGUI2] File size: %u\n", sz ); fflush( stderr );
					fs->Close( fh );
				}
			}
		}

		// Test panel creation (VPANEL fix verification)
		fprintf( stderr, "[VGUI2] Creating test panel...\n" ); fflush( stderr );
		{
			vgui2::Panel *testPanel = new vgui2::Panel( NULL, "TestPanel" );
			fprintf( stderr, "[VGUI2] Panel created: %p, VPANEL=%lu\n", (void*)testPanel, (unsigned long)testPanel->GetVPanel() ); fflush( stderr );
			testPanel->SetBounds( 0, 0, width, height );
			fprintf( stderr, "[VGUI2] Panel bounds set\n" ); fflush( stderr );
			testPanel->MarkForDeletion();
			fprintf( stderr, "[VGUI2] Test panel OK!\n" ); fflush( stderr );
		}

		// Test KeyValues LoadFromBuffer
		fprintf( stderr, "[VGUI2] Testing LoadFromBuffer...\n" ); fflush( stderr );
		{
			KeyValues *kv = new KeyValues( "Test" );
			fprintf( stderr, "[VGUI2] KV created, sizeof(KeyValues)=%zu\n", sizeof(KeyValues) ); fflush( stderr );
			bool ok = kv->LoadFromBuffer( "test", "\"Test\" { \"key\" \"value\" }" );
			fprintf( stderr, "[VGUI2] LoadFromBuffer: %s\n", ok ? "yes" : "no" ); fflush( stderr );
			kv->deleteThis();
		}

		// Create root panel and set as embedded
		fprintf( stderr, "[VGUI2] Creating root panel...\n" ); fflush( stderr );
		vgui2::Panel *rootPanel = new vgui2::Panel( NULL, "RootPanel" );
		rootPanel->SetBounds( 0, 0, width, height );
		rootPanel->SetPaintBackgroundEnabled( false );
		rootPanel->SetVisible( true );
		inst->rootPanel = rootPanel->GetVPanel();
		vgui2::surface()->SetEmbeddedPanel( inst->rootPanel );
		fprintf( stderr, "[VGUI2] Root panel set as embedded: VPANEL=%lu\n", (unsigned long)inst->rootPanel ); fflush( stderr );

		// Load scheme
		fprintf( stderr, "[VGUI2] Loading scheme...\n" ); fflush( stderr );
		vgui2::HScheme hScheme = vgui2::scheme()->LoadSchemeFromFile( "resource/SourceScheme.res", "Scheme" );
		fprintf( stderr, "[VGUI2] Scheme: handle=%lu\n", (unsigned long)hScheme ); fflush( stderr );

		// Create the server browser
		fprintf( stderr, "[VGUI2] Creating server browser...\n" ); fflush( stderr );
		CreateServerBrowser( inst );
		fprintf( stderr, "[VGUI2] Server browser created\n" ); fflush( stderr );
	}
	else
	{
		fprintf( stderr, "[VGUI2] VGuiControls_Init failed - using manual rendering\n" );
	}

	// Always mark as initialized - we'll use manual rendering as fallback
	inst->initialized = true;

	return (jlong)(uintptr_t)inst;
}

JNIEXPORT jobject JNICALL Java_club_pindour_ui_UiBridge_nativeRenderAndGetCommands(
	JNIEnv *env, jclass,
	jlong instPtr, jint width, jint height,
	jfloat mouseX, jfloat mouseY, jboolean mouseDown,
	jfloat scrollY, jfloat deltaTime )
{
	VguiInstance *inst = (VguiInstance *)(uintptr_t)instPtr;
	if ( !inst || !inst->initialized )
		return nullptr;

	static int frameCount = 0;
	frameCount++;
	if ( frameCount <= 5 )
	{
		fprintf( stderr, "[VGUI2] Frame %d: inst=%p surface=%p w=%d h=%d\n", frameCount, (void*)inst, (void*)inst->surface, (int)width, (int)height ); fflush( stderr );
	}

	// Update screen size
	inst->surface->SetScreenSize( width, height );
	inst->surface->ClearRenderCmds();

	// Try VGUI2 rendering if fully initialized
	if ( inst->serverBrowser && vgui2::ivgui() )
	{
		// Update root panel to match screen size
		vgui2::ipanel()->SetSize( inst->rootPanel, width, height );

		// Resize server browser to fit (80% of screen, centered)
		int bw = (int)( width * 0.8f );
		int bh = (int)( height * 0.8f );
		int bx = ( width - bw ) / 2;
		int by = ( height - bh ) / 2;
		inst->serverBrowser->SetBounds( bx, by, bw, bh );
		inst->serverBrowser->InvalidateLayout( true );

		// Feed mouse
		vgui2::IInputInternal *inputInternal = vgui2::input();
		if ( inputInternal )
		{
			inputInternal->InternalCursorMoved( (int)mouseX, (int)mouseY );
			if ( mouseDown )
				inputInternal->InternalMousePressed( vgui2::MOUSE_LEFT );
			if ( scrollY != 0.0f )
				inputInternal->InternalMouseWheeled( (int)scrollY );
		}

		vgui2::ivgui()->RunFrame();

		vgui2::VPANEL root = inst->rootPanel;
		inst->surface->SolveTraverse( root, true );
		inst->surface->PaintTraverse( root );
	}
	else
	{
		// Manual fallback: render a CS 1.6 style server browser directly
		// This proves the rendering pipeline works while VGUI2 init is being debugged
		float bx = width * 0.1f, by = height * 0.1f;
		float bw = width * 0.8f, bh = height * 0.8f;

		// Background
		RenderCmd bg = {};
		bg.type = CMD_RECTANGLE;
		bg.x = bx; bg.y = by; bg.w = bw; bg.h = bh;
		bg.r = 62/255.f; bg.g = 70/255.f; bg.b = 55/255.f; bg.a = 0.95f;
		inst->surface->EmitCmd( bg );

		// Title bar
		RenderCmd titleBar = {};
		titleBar.type = CMD_RECTANGLE;
		titleBar.x = bx; titleBar.y = by; titleBar.w = bw; titleBar.h = 24;
		titleBar.r = 90/255.f; titleBar.g = 105/255.f; titleBar.b = 79/255.f; titleBar.a = 1.0f;
		inst->surface->EmitCmd( titleBar );

		// Title text
		RenderCmd title = {};
		title.type = CMD_TEXT;
		title.x = bx + 8; title.y = by + 4;
		title.w = 200; title.h = 16;
		title.r = 1.0f; title.g = 1.0f; title.b = 1.0f; title.a = 1.0f;
		title.fontId = 0; title.fontSz = 14; title.lineH = 16;
		title.text = L"Servers";
		inst->surface->EmitCmd( title );

		// Border
		RenderCmd border = {};
		border.type = CMD_BORDER;
		border.x = bx; border.y = by; border.w = bw; border.h = bh;
		border.r = 29/255.f; border.g = 34/255.f; border.b = 26/255.f; border.a = 1.0f;
		border.borderW = 2.0f;
		inst->surface->EmitCmd( border );

		// Column headers background
		RenderCmd headerBg = {};
		headerBg.type = CMD_RECTANGLE;
		headerBg.x = bx + 4; headerBg.y = by + 54; headerBg.w = bw - 8; headerBg.h = 20;
		headerBg.r = 76/255.f; headerBg.g = 88/255.f; headerBg.b = 68/255.f; headerBg.a = 1.0f;
		inst->surface->EmitCmd( headerBg );

		// Column headers text
		const wchar_t *headers[] = { L"Server Name", L"Map", L"Players", L"Latency" };
		float hx[] = { bx+8, bx+bw*0.5f, bx+bw*0.7f, bx+bw*0.85f };
		for ( int i = 0; i < 4; i++ )
		{
			RenderCmd hdr = {};
			hdr.type = CMD_TEXT;
			hdr.x = hx[i]; hdr.y = by + 56;
			hdr.w = 100; hdr.h = 14;
			hdr.r = 1.0f; hdr.g = 1.0f; hdr.b = 1.0f; hdr.a = 1.0f;
			hdr.fontId = 0; hdr.fontSz = 12; hdr.lineH = 14;
			hdr.text = headers[i];
			inst->surface->EmitCmd( hdr );
		}

		// Server list background
		RenderCmd listBg = {};
		listBg.type = CMD_RECTANGLE;
		listBg.x = bx + 4; listBg.y = by + 74; listBg.w = bw - 8; listBg.h = bh - 140;
		listBg.r = 40/255.f; listBg.g = 46/255.f; listBg.b = 34/255.f; listBg.a = 1.0f;
		inst->surface->EmitCmd( listBg );

		// Fake server rows
		struct { const wchar_t *name; const wchar_t *map; const wchar_t *players; const wchar_t *ping; } servers[] = {
			{ L"de_dust2 24/7 | FastDL",     L"de_dust2",   L"18/32",  L"25" },
			{ L"AWP Only | Headshot",        L"awp_map",    L"14/20",  L"42" },
			{ L"GunGame Arena #1",           L"gg_simpsons",L"24/32",  L"31" },
			{ L"Surf | RPG | Timer",         L"surf_mesa",  L"8/24",   L"55" },
			{ L"Classic Competitive",        L"de_inferno", L"10/10",  L"18" },
			{ L"Zombie Mod | FastDL",        L"zm_lila",    L"28/32",  L"37" },
			{ L"Deathmatch FFA",             L"de_nuke",    L"16/24",  L"22" },
			{ L"Jailbreak v3.0",             L"jb_prison",  L"20/32",  L"44" },
			{ L"KZ | Climb | Timer",         L"kz_bhop",    L"6/20",   L"29" },
			{ L"Public | de_dust2",          L"de_dust2",   L"22/32",  L"15" },
		};

		for ( int i = 0; i < 10; i++ )
		{
			float ry = by + 76 + i * 18;
			if ( ry + 18 > by + bh - 66 ) break;

			// Alternating row colors
			if ( i % 2 == 0 )
			{
				RenderCmd rowBg = {};
				rowBg.type = CMD_RECTANGLE;
				rowBg.x = bx + 4; rowBg.y = ry; rowBg.w = bw - 8; rowBg.h = 18;
				rowBg.r = 50/255.f; rowBg.g = 57/255.f; rowBg.b = 44/255.f; rowBg.a = 0.5f;
				inst->surface->EmitCmd( rowBg );
			}

			// Server name
			RenderCmd name = {};
			name.type = CMD_TEXT;
			name.x = hx[0]; name.y = ry + 2;
			name.w = 200; name.h = 14;
			name.r = 216/255.f; name.g = 222/255.f; name.b = 211/255.f; name.a = 1.0f;
			name.fontId = 0; name.fontSz = 11; name.lineH = 14;
			name.text = servers[i].name;
			inst->surface->EmitCmd( name );

			// Map
			RenderCmd map = {};
			map.type = CMD_TEXT;
			map.x = hx[1]; map.y = ry + 2;
			map.w = 100; map.h = 14;
			map.r = 216/255.f; map.g = 222/255.f; map.b = 211/255.f; map.a = 1.0f;
			map.fontId = 0; map.fontSz = 11; map.lineH = 14;
			map.text = servers[i].map;
			inst->surface->EmitCmd( map );

			// Players
			RenderCmd pl = {};
			pl.type = CMD_TEXT;
			pl.x = hx[2]; pl.y = ry + 2;
			pl.w = 50; pl.h = 14;
			pl.r = 216/255.f; pl.g = 222/255.f; pl.b = 211/255.f; pl.a = 1.0f;
			pl.fontId = 0; pl.fontSz = 11; pl.lineH = 14;
			pl.text = servers[i].players;
			inst->surface->EmitCmd( pl );

			// Ping
			RenderCmd ping = {};
			ping.type = CMD_TEXT;
			ping.x = hx[3]; ping.y = ry + 2;
			ping.w = 40; ping.h = 14;
			ping.r = 216/255.f; ping.g = 222/255.f; ping.b = 211/255.f; ping.a = 1.0f;
			ping.fontId = 0; ping.fontSz = 11; ping.lineH = 14;
			ping.text = servers[i].ping;
			inst->surface->EmitCmd( ping );
		}

		// Bottom buttons
		float btnY = by + bh - 56;
		const wchar_t *btns[] = { L"Connect", L"Refresh All", L"Add Server..." };
		float btnX = bx + 8;
		for ( int i = 0; i < 3; i++ )
		{
			float btnW = (i == 0) ? 80 : 100;

			// Button bg
			RenderCmd btnBg = {};
			btnBg.type = CMD_RECTANGLE;
			btnBg.x = btnX; btnBg.y = btnY; btnBg.w = btnW; btnBg.h = 24;
			btnBg.r = 76/255.f; btnBg.g = 88/255.f; btnBg.b = 68/255.f; btnBg.a = 1.0f;
			inst->surface->EmitCmd( btnBg );

			// Button border (raised look)
			RenderCmd btnBdr = {};
			btnBdr.type = CMD_BORDER;
			btnBdr.x = btnX; btnBdr.y = btnY; btnBdr.w = btnW; btnBdr.h = 24;
			btnBdr.r = 200/255.f; btnBdr.g = 200/255.f; btnBdr.b = 200/255.f; btnBdr.a = 0.5f;
			btnBdr.borderW = 1.0f;
			inst->surface->EmitCmd( btnBdr );

			// Button text
			RenderCmd btnTxt = {};
			btnTxt.type = CMD_TEXT;
			btnTxt.x = btnX + 8; btnTxt.y = btnY + 5;
			btnTxt.w = btnW - 16; btnTxt.h = 14;
			btnTxt.r = 1.0f; btnTxt.g = 1.0f; btnTxt.b = 1.0f; btnTxt.a = 1.0f;
			btnTxt.fontId = 0; btnTxt.fontSz = 12; btnTxt.lineH = 14;
			btnTxt.text = btns[i];
			inst->surface->EmitCmd( btnTxt );

			btnX += btnW + 8;
		}

		// Progress bar
		RenderCmd progBg = {};
		progBg.type = CMD_RECTANGLE;
		progBg.x = bx + 4; progBg.y = by + bh - 24; progBg.w = bw - 8; progBg.h = 12;
		progBg.r = 40/255.f; progBg.g = 46/255.f; progBg.b = 34/255.f; progBg.a = 1.0f;
		inst->surface->EmitCmd( progBg );

		RenderCmd progFg = {};
		progFg.type = CMD_RECTANGLE;
		progFg.x = bx + 4; progFg.y = by + bh - 24; progFg.w = (bw - 8) * 0.75f; progFg.h = 12;
		progFg.r = 107/255.f; progFg.g = 126/255.f; progFg.b = 94/255.f; progFg.a = 1.0f;
		inst->surface->EmitCmd( progFg );
	}

	// Convert render commands to Java List<RenderCmd>
	const RenderCmdList &cmds = inst->surface->GetRenderCmds();
	if ( frameCount <= 3 )
	{
		fprintf( stderr, "[VGUI2] Frame %d: %zu commands, screen=%dx%d\n", frameCount, cmds.size(), (int)width, (int)height ); fflush( stderr );
	}

	jclass listClass = env->FindClass( "java/util/ArrayList" );
	jmethodID listCtor = env->GetMethodID( listClass, "<init>", "(I)V" );
	jmethodID listAdd = env->GetMethodID( listClass, "add", "(Ljava/lang/Object;)Z" );

	jclass cmdClass = env->FindClass( "club/pindour/ui/RenderCmd" );
	if ( !cmdClass )
	{
		fprintf( stderr, "[VGUI2] ERROR: Cannot find class club/pindour/ui/RenderCmd\n" );
		return nullptr;
	}

	// RenderCmd(float x13, int type, String text, int fontId, int fontSz, int lineH, int imgId)
	// = 13 floats + 1 int + 1 String + 4 ints
	jmethodID cmdCtor = env->GetMethodID( cmdClass, "<init>",
		"(FFFFFFFFFFFFFILjava/lang/String;IIII)V" );
	if ( !cmdCtor )
	{
		fprintf( stderr, "[VGUI2] ERROR: Cannot find RenderCmd constructor\n" );
		return nullptr;
	}

	jobject jList = env->NewObject( listClass, listCtor, (jint)cmds.size() );

	for ( const auto &cmd : cmds )
	{
		jstring jText = nullptr;
		if ( !cmd.text.empty() )
		{
			// Convert wchar_t (UTF-32 on Linux, 4 bytes) to jchar (UTF-16, 2 bytes)
			std::vector<jchar> utf16;
			utf16.reserve( cmd.text.length() );
			for ( wchar_t wc : cmd.text )
			{
				if ( wc <= 0xFFFF )
					utf16.push_back( (jchar)wc );
				else
				{
					// Surrogate pair for chars above BMP
					wc -= 0x10000;
					utf16.push_back( (jchar)( 0xD800 + ( wc >> 10 ) ) );
					utf16.push_back( (jchar)( 0xDC00 + ( wc & 0x3FF ) ) );
				}
			}
			jText = env->NewString( utf16.data(), (jsize)utf16.size() );
		}

		jobject jCmd = env->NewObject( cmdClass, cmdCtor,
			cmd.x, cmd.y, cmd.w, cmd.h,
			cmd.r, cmd.g, cmd.b, cmd.a,
			cmd.rtl, cmd.rtr, cmd.rbl, cmd.rbr,
			cmd.borderW, cmd.type, jText,
			cmd.fontId, cmd.fontSz, cmd.lineH, cmd.imgId );

		env->CallBooleanMethod( jList, listAdd, jCmd );
		env->DeleteLocalRef( jCmd );
		if ( jText ) env->DeleteLocalRef( jText );
	}

	return jList;
}

JNIEXPORT jbyteArray JNICALL Java_club_pindour_ui_UiBridge_nativeGetFontData(
	JNIEnv *env, jclass )
{
	if ( s_fontData.empty() )
		return nullptr;

	jbyteArray arr = env->NewByteArray( (jsize)s_fontData.size() );
	env->SetByteArrayRegion( arr, 0, (jsize)s_fontData.size(), (jbyte *)s_fontData.data() );
	return arr;
}

JNIEXPORT jint JNICALL Java_club_pindour_ui_UiBridge_nativeGetImageCount(
	JNIEnv *, jclass )
{
	return 0;
}

JNIEXPORT jbyteArray JNICALL Java_club_pindour_ui_UiBridge_nativeGetImageData(
	JNIEnv *, jclass, jint )
{
	return nullptr;
}

JNIEXPORT void JNICALL Java_club_pindour_ui_UiBridge_nativeDestroy(
	JNIEnv *, jclass, jlong instPtr )
{
	VguiInstance *inst = (VguiInstance *)(uintptr_t)instPtr;
	if ( inst )
	{
		if ( inst->serverBrowser )
			inst->serverBrowser->MarkForDeletion();

		if ( vgui2::ivgui() )
			vgui2::ivgui()->Stop();

		delete inst->surface;
		delete inst;
		s_pMcSurface = nullptr;
	}
}

} // extern "C"
