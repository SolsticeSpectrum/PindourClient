# VGUI2 Standalone Library + Minecraft Integration Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Extract Valve's VGUI2 from the Source Engine into a standalone UI library with zero engine dependencies, then integrate it into Minecraft via C++ JNI to create an authentic CS 1.6 / Steam UI themed server browser.

**Architecture:** VGUI2 already abstracts rendering through ISurface - the host provides the rendering backend. We strip tier0/tier1/vstdlib/filesystem engine dependencies by making the UTL headers self-contained (not replacing them - preserving Valve's API). Font metrics are handled C++-side via stb_truetype (avoids synchronous JNI upcalls during layout). The Java side implements ISurface via NanoVG through a JNI bridge that outputs RenderCmd arrays, exactly like the Clay mod pattern.

**Tech Stack:** C++17, VGUI2 (modified standalone), JNI, NanoVG (Java/LWJGL), Fabric 1.21.11, CMake

---

## File Structure

```
vgui2/
  CMakeLists.txt                          # Builds standalone vgui2 static lib
  standalone/                             # Self-contained replacements for engine deps
    tier0/
      dbg.h                               # Assert/Msg/Warning -> printf/assert
      platform.h                          # Platform detection, DLL export macros
      basetypes.h                         # Base type definitions
      memalloc.h                          # Simplified memory (malloc/free)
      memdbgon.h                          # No-op (memory debug markers removed)
      memdbgoff.h                         # No-op
      vprof.h                             # No-op (profiling stubs)
      icommandline.h                      # Minimal command line (returns empty)
      threadtools.h                       # Minimal threading primitives
      minidump.h                          # No-op
    tier1/
      interface.h                         # Simplified interface system (no DLL loading)
      utlpriorityqueue.h                  # Self-contained priority queue (used by CVGui message queue)
      KeyValues.h                         # Self-contained KeyValues (no filesystem dep)
      KeyValues.cpp                       #
      utlvector.h                         # Self-contained (remove tier0/memalloc dep)
      utlmemory.h                         # Self-contained memory allocator
      utlrbtree.h                         # Self-contained red-black tree
      utldict.h                           # Self-contained dictionary
      utlsymbol.h                         # Self-contained string interning
      utlsymbol.cpp                       #
      utlbuffer.h                         # Self-contained buffer
      utlbuffer.cpp                       #
      utlstring.h                         # Self-contained string class
      utllinkedlist.h                     # Self-contained linked list
      utlhandletable.h                    # Self-contained handle table
      utlmap.h                            # Self-contained map
      utlflags.h                          # Self-contained bit flags
      utlsortvector.h                     # Self-contained sorted vector
      strtools.h                          # String utilities (standalone)
      strtools.cpp                        #
      characterset.h                      # Character classification
      characterset.cpp                    #
      generichash.h                       # Hash functions
      generichash.cpp                     #
    vstdlib/
      IKeyValuesSystem.h                  # KeyValues factory (self-contained)
    appframework/
      IAppSystem.h                        # Base interface class (simplified)
    Color.h                               # RGBA Color class (standalone)
    bitmap/
      imageformat.h                       # ImageFormat enum only
    mathlib/
      vector2d.h                          # Vector2D (standalone)
    inputsystem/
      ButtonCode.h                        # Button code enums
      InputEnums.h                        # Input enums
    filesystem.h                          # Minimal IFileSystem (stdio-backed)
    xbox/
      xboxstubs.h                         # No-op stubs for Xbox types
    tier3/
      tier3.h                             # Standalone tier3 globals (plain extern pointers)
  thirdparty/
    stb_truetype.h                        # Font metrics + glyph rasterization (single header)
  public/
    vgui/                                 # VGUI2 public interfaces (kept as-is)
      VGUI.h
      IVGui.h
      ISurface.h
      IPanel.h
      IScheme.h
      IInput.h
      IInputInternal.h
      ISystem.h
      ILocalize.h
      IBorder.h
      IImage.h
      IClientPanel.h
      Cursor.h
      Dar.h
      KeyCode.h
      MouseCode.h
      Point.h
      keyrepeat.h
    vgui_controls/                        # Control public headers (kept as-is)
      Controls.h
      Panel.h
      EditablePanel.h
      Frame.h
      Button.h
      Label.h
      TextEntry.h
      ListPanel.h
      ComboBox.h
      ScrollBar.h
      Slider.h
      ProgressBar.h
      PropertySheet.h
      ImagePanel.h
      TextImage.h
      Image.h
      ImageList.h
      Menu.h
      MenuItem.h
      MenuButton.h
      MessageBox.h
      CheckButton.h
      RadioButton.h
      ToggleButton.h
      RichText.h
      Tooltip.h
      PHandle.h
      AnimationController.h
      FocusNavGroup.h
      BuildGroup.h
      SectionedListPanel.h
      DialogManager.h
      URLLabel.h
      Divider.h
      AnimatingImagePanel.h
      BitmapImagePanel.h
      ExpandButton.h
      InputDialog.h
  src/                                    # VGUI2 core implementation
    vgui.cpp                              # CVGui - main engine
    VPanel.h                              #
    VPanel.cpp                            # Internal panel hierarchy
    VPanelWrapper.cpp                     # IPanel wrapper around VPanel
    vgui_internal.h                       #
    vgui_internal.cpp                     # Global interface pointers
    Scheme.cpp                            # CSchemeManager
    Border.cpp                            # Border rendering
    VGUI_Border.h                         #
    ImageBorder.h                         #
    ImageBorder.cpp                       #
    ScalableImageBorder.h                 #
    ScalableImageBorder.cpp               #
    Bitmap.cpp                            # Bitmap image loading
    bitmap.h                              #
    MemoryBitmap.cpp                      # In-memory bitmaps
    Memorybitmap.h                        #
    InputWin32.cpp                        # Input handling (rename to Input.cpp)
    keyrepeat.cpp                         # Key repeat logic
    vgui_key_translation.h               #
    vgui_key_translation.cpp              # Key code translation
    LocalizedStringTable.cpp              # Localization
    System.cpp                            # ISystem implementation
    system_posix.cpp                      # POSIX system implementation
    MessageListener.cpp                   #
    IMessageListener.h                    #
  vgui_controls/                          # Control implementations
    controls.cpp                          # Initialization
    Panel.cpp                             # Base panel (8930 lines - keep all)
    EditablePanel.cpp                     #
    Frame.cpp                             #
    Button.cpp                            #
    Label.cpp                             #
    TextEntry.cpp                         #
    ListPanel.cpp                         #
    ComboBox.cpp                          #
    ScrollBar.cpp                         #
    Slider.cpp                            #
    ProgressBar.cpp                       #
    PropertySheet.cpp                     #
    ImagePanel.cpp                        #
    Image.cpp                             #
    ImageList.cpp                         #
    Menu.cpp                              #
    MenuItem.cpp                          #
    MenuButton.cpp                        #
    MessageBox.cpp                        #
    CheckButton.cpp                       #
    AnimationController.cpp               #
    FocusNavGroup.cpp                     #
    BuildGroup.cpp                        #
    BuildModeDialog.cpp                   #
    BuildFactoryHelper.cpp                #
    TextImage.cpp                         #
    RichText.cpp                          #
    Tooltip.cpp                           #
    SectionedListPanel.cpp                #
    AnimatingImagePanel.cpp               #
    BitmapImagePanel.cpp                  #
    Divider.cpp                           #
    ExpandButton.cpp                      #
    CircularProgressBar.cpp               #
    URLLabel.cpp                          #
    DirectorySelectDialog.cpp             #
    FileOpenDialog.cpp                    #
    InputDialog.cpp                       #
    RadioButton.cpp                       #
    ToggleButton.cpp                      #
    CheckButtonList.cpp                   #

vgui-jni/                                 # JNI bridge (new)
  CMakeLists.txt                          # Builds JNI shared library, links vgui2
  src/
    mc_surface.h                          # ISurface impl: captures draw cmds as RenderCmd
    mc_surface.cpp                        #
    mc_input.h                            # IInputInternal impl: receives input from Java
    mc_input.cpp                          #
    mc_system.h                           # ISystem impl: time, clipboard, etc.
    mc_system.cpp                         #
    mc_filesystem.h                       # IFileSystem impl: loads resources from JAR
    mc_filesystem.cpp                     #
    mc_localize.h                         # ILocalize impl: English-only passthrough
    mc_localize.cpp                       #
    server_browser.h                      # Server browser panel using VGUI2 controls
    server_browser.cpp                    #
    jni_bridge.cpp                        # JNI entry points matching UiBridge natives
    render_cmd.h                          # RenderCmd structure definition

src/main/resources/
  vgui/
    resource/
      SourceScheme.res                    # CS 1.6 / Steam green-dark color scheme
      ServerBrowser.res                   # Server browser panel layout
    fonts/
      tahoma.ttf                          # Default VGUI font (Tahoma)
```

---

## Compilation Exclusions

These files are **intentionally excluded** from the vgui2 static library build:

**vgui2/src/ exclusions:**
- `Surface.cpp` - Win32/GDI ISurface implementation (replaced by McSurface)
- `fileimage.cpp` / `fileimage.h` - TGA loading with Windows deps (not needed)

**vgui_controls/ exclusions:**
- `consoledialog.cpp` - Depends on ConVar/ICvar
- `cvartogglecheckbutton.cpp` - Depends on ConVar
- `HTML.cpp` - Depends on Steam/CEF
- `PerforceFileExplorer.cpp`, `PerforceFileList.cpp`, `perforcefilelistframe.cpp` - Perforce integration
- `ControllerMap.cpp` - Xbox controller mapping

**vgui2/src/ modifications:**
- `vgui.cpp` - Remove `#include "VGuiMatSurface/IMatSystemSurface.h"` (does not exist standalone)
- `vgui_internal.h` - Replace `#include "xbox/xboxstubs.h"` with standalone stub
- `InputWin32.cpp` - Rename to `Input.cpp`, strip Windows IME code

## Font Metrics Strategy

VGUI2 calls font metrics **synchronously** during layout (Panel::PerformLayout -> ISurface::GetTextSize/GetCharABCwide). These must return immediately - no JNI round-trip.

**Solution:** Embed `stb_truetype.h` in the C++ side. McSurface loads TTF fonts via stb_truetype for metrics (GetCharABCwide, GetFontTall, GetTextSize). Actual glyph rendering still happens on the Java/NanoVG side via CMD_TEXT render commands. This gives us:
- Accurate font metrics matching NanoVG (both use TTF)
- Zero JNI calls during layout
- Font data loaded once, shared between C++ metrics and Java rendering

## Filesystem Strategy

Multiple vgui_controls (AnimationController, Panel, BuildGroup, EditablePanel) call `g_pFullFileSystem`. This global pointer is set during VGUI2 standalone initialization to point at McFileSystem. McFileSystem uses `fopen`/`fread` for .res files extracted from the JAR to a temp directory.

---

## Phase 1: Make Standalone Headers Self-Contained

### Task 1: Create standalone tier0 headers

**Files:**
- Modify: `vgui2/standalone/tier0/dbg.h`
- Modify: `vgui2/standalone/tier0/platform.h`
- Modify: `vgui2/standalone/tier0/basetypes.h`
- Create: `vgui2/standalone/tier0/memalloc.h` (simplified)
- Create: `vgui2/standalone/tier0/memdbgon.h` (no-op)
- Create: `vgui2/standalone/tier0/memdbgoff.h` (no-op)
- Create: `vgui2/standalone/tier0/vprof.h` (no-op)
- Create: `vgui2/standalone/tier0/icommandline.h` (minimal)
- Create: `vgui2/standalone/tier0/threadtools.h` (minimal)

**Goal:** Replace Source Engine tier0 with self-contained headers. Follow Valve coding conventions - same comment style, same macro names, same include guards.

- [ ] **Step 1:** Rewrite `dbg.h` - Keep Assert(), Msg(), Warning(), Error() macros but implement with `<cassert>` and `<cstdio>`. Keep Valve's comment headers. Remove all tier0 internal deps.

- [ ] **Step 2:** Rewrite `platform.h` - Keep PLATFORM_WINDOWS/LINUX/OSX detection, DLL_EXPORT/IMPORT macros, FORCEINLINE, abstract_class. Remove Windows.h dependency. Use `<cstdint>` for types.

- [ ] **Step 3:** Rewrite `basetypes.h` - Keep type aliases (byte, uint, int32, etc.), MAX_PATH, ARRAYSIZE. Standalone.

- [ ] **Step 4:** Create no-op `memdbgon.h` / `memdbgoff.h` - Empty files that do nothing. Original enables memory tracking via overriding new/delete.

- [ ] **Step 5:** Create no-op `vprof.h` - Define VPROF(), VPROF_BUDGET() etc. as empty macros.

- [ ] **Step 6:** Create minimal `icommandline.h` - ICommandLine interface with `FindParm()` always returning 0, `ParmValue()` returning "".

- [ ] **Step 7:** Create minimal `threadtools.h` - CThreadFastMutex as no-op, AUTO_LOCK as no-op (VGUI2 is single-threaded in our use).

- [ ] **Step 8:** Create minimal `memalloc.h` - Define `MEM_ALLOC_CREDIT()` and related as no-ops. Keep MemAlloc_Alloc/Free as malloc/free wrappers.

- [ ] **Step 9:** Verify: all tier0 headers compile standalone with `g++ -fsyntax-only -std=c++17 -I vgui2/standalone`

---

### Task 2: Make tier1 UTL containers self-contained

**Files:**
- Modify: `vgui2/standalone/tier1/utlmemory.h`
- Modify: `vgui2/standalone/tier1/utlvector.h`
- Modify: `vgui2/standalone/tier1/utlrbtree.h`
- Modify: `vgui2/standalone/tier1/utldict.h`
- Modify: `vgui2/standalone/tier1/utllinkedlist.h`
- Modify: `vgui2/standalone/tier1/utlsymbol.h`
- Modify: `vgui2/standalone/tier1/utlbuffer.h`
- Modify: `vgui2/standalone/tier1/utlhandletable.h`
- Modify: `vgui2/standalone/tier1/utlmap.h`
- Modify: `vgui2/standalone/tier1/utlflags.h`
- Modify: `vgui2/standalone/tier1/utlsortvector.h`
- Modify: `vgui2/standalone/tier1/utlstring.h`

**Goal:** Remove tier0 dependencies from UTL headers. They currently include `tier0/dbg.h`, `tier0/memalloc.h`, `tier0/platform.h`. Point these at our standalone tier0 instead. Keep the EXACT same API - CUtlVector<T>, CUtlDict<T,I>, etc.

- [ ] **Step 1:** Edit `utlmemory.h` - Replace `#include "tier0/dbg.h"` with our standalone version. Replace `MemAlloc_Alloc`/`MemAlloc_Free` with `malloc`/`free`. Keep all CUtlMemory methods identical.

- [ ] **Step 2:** Edit `utlvector.h` - Should only depend on utlmemory.h and dbg.h. Verify it compiles standalone.

- [ ] **Step 3:** Edit `utlrbtree.h`, `utldict.h`, `utllinkedlist.h`, `utlmap.h` - Same treatment. Remove engine deps, keep API.

- [ ] **Step 4:** Edit `utlsymbol.h` + `.cpp` - Make self-contained. Uses utlvector and utlrbtree internally.

- [ ] **Step 5:** Edit `utlbuffer.h` + `.cpp` - Make self-contained. Remove vstdlib dependencies.

- [ ] **Step 6:** Edit `utlhandletable.h` - Used by CVGui for panel handle management. Make self-contained.

- [ ] **Step 7:** Edit remaining UTL headers (utlflags, utlsortvector, utlstring).

- [ ] **Step 8:** Verify: compile all UTL headers together with a test program that creates CUtlVector<int>, CUtlDict<int,int>, CUtlRBTree<int,int>.

---

### Task 3: Standalone KeyValues

**Files:**
- Modify: `vgui2/standalone/tier1/KeyValues.h`
- Modify: `vgui2/standalone/tier1/KeyValues.cpp`
- Modify: `vgui2/standalone/vstdlib/IKeyValuesSystem.h`
- Modify: `vgui2/standalone/Color.h`

**Goal:** KeyValues is CRITICAL - entire scheme system depends on it. Make it self-contained. KeyValues reads .res files (Valve's INI-like format). Must parse correctly.

- [ ] **Step 1:** Edit `KeyValues.h` - Remove `IFileSystem` dependency. Add `LoadFromFile(const char *path)` that uses `fopen/fread`. Remove ConVar refs. Keep entire KeyValues API.

- [ ] **Step 2:** Edit `KeyValues.cpp` - Replace `g_pFullFileSystem->ReadFile()` with stdio. Replace `IKeyValuesSystem` factory with a static singleton. Remove all `#ifdef POSIX` / `#ifdef _WIN32` for filesystem-specific code. Keep the tokenizer/parser intact.

- [ ] **Step 3:** Create standalone `IKeyValuesSystem.h` - Simple implementation of the KeyValues pool allocator using malloc/free.

- [ ] **Step 4:** Make `Color.h` standalone - Remove Scheme::SchemeColor dependency. Keep Color(r,g,b,a) and all operators.

- [ ] **Step 5:** Test: Write a small program that loads a .res file with KeyValues and reads colors/fonts from it.

---

### Task 4: Standalone interface system and IAppSystem

**Files:**
- Modify: `vgui2/standalone/tier1/interface.h`
- Modify: `vgui2/standalone/appframework/IAppSystem.h`

**Goal:** Simplify the interface system. No DLL loading, no CreateInterfaceFn factories. Direct instantiation.

- [ ] **Step 1:** Rewrite `interface.h` - Keep `IBaseInterface` with virtual destructor. Keep `EXPOSE_SINGLE_INTERFACE_GLOBALVAR` macro but make it a simple global variable declaration (no registration linked list). Remove DLL loading code.

- [ ] **Step 2:** Simplify `IAppSystem.h` - Keep the interface but stub Connect/Disconnect/Init/Shutdown to return true/do nothing. VGUI2 interfaces inherit from this.

- [ ] **Step 3:** Verify: ISurface.h, IVGui.h, IScheme.h compile with the simplified interface.h.

---

## Phase 2: Modify VGUI2 Core for Standalone

### Task 5: Strip engine deps from vgui2/src/ core files

**Files:**
- Modify: `vgui2/src/vgui.cpp`
- Modify: `vgui2/src/VPanel.cpp`
- Modify: `vgui2/src/VPanel.h`
- Modify: `vgui2/src/vgui_internal.h`
- Modify: `vgui2/src/vgui_internal.cpp`
- Modify: `vgui2/src/VPanelWrapper.cpp`

**Goal:** Make the VGUI2 core compile against standalone headers. Replace `CTier3AppSystem<IVGui>` base class with direct `IVGui` implementation. Replace interface factory loading with direct pointer assignment.

- [ ] **Step 1:** Edit `vgui.cpp` - Replace `CTier3AppSystem<IVGui>` base with simple `IVGui`. Remove tier3.h. Replace EXPOSE_SINGLE_INTERFACE_GLOBALVAR with simple global. Remove vprof calls. Replace Msg/Warning with standalone dbg.h. Add `VGUI_InitStandalone(ISurface*, IInput*, IScheme*, ISystem*)` function for direct initialization.

- [ ] **Step 2:** Edit `vgui_internal.h/cpp` - Replace `VGui_InternalLoadInterfaces(CreateInterfaceFn*)` with direct pointer setters. Remove factory system.

- [ ] **Step 3:** Edit `VPanel.cpp` - Remove minidump.h. Ensure Dar<> works with standalone Dar.h (it's a simple dynamic array in public/vgui/Dar.h).

- [ ] **Step 4:** Edit `VPanelWrapper.cpp` - Remove tier3 refs. This wraps VPanel as IPanel interface.

- [ ] **Step 5:** Verify: All vgui2/src/ files compile with standalone includes.

---

### Task 6: Strip engine deps from Scheme, Border, Bitmap, System

**Files:**
- Modify: `vgui2/src/Scheme.cpp`
- Modify: `vgui2/src/Border.cpp`
- Modify: `vgui2/src/Bitmap.cpp`
- Modify: `vgui2/src/MemoryBitmap.cpp`
- Modify: `vgui2/src/System.cpp`
- Modify: `vgui2/src/system_posix.cpp`
- Modify: `vgui2/src/LocalizedStringTable.cpp`

**Goal:** Scheme loads .res files - replace IFileSystem with stdio. System provides time/clipboard - use POSIX. Localization can be English-only stub.

- [ ] **Step 1:** Edit `Scheme.cpp` - Replace `g_pFullFileSystem` calls with `fopen`/`KeyValues::LoadFromFile`. Remove SteamBootStrapper. Remove ConVar refs. Keep all scheme parsing logic.

- [ ] **Step 2:** Edit `Border.cpp`, `ImageBorder.cpp`, `ScalableImageBorder.cpp` - These paint borders via ISurface. Minimal engine deps. Remove memdbgon.

- [ ] **Step 3:** Edit `Bitmap.cpp`, `MemoryBitmap.cpp` - Image loading. Replace filesystem with stdio. Keep ISurface texture calls.

- [ ] **Step 4:** Edit `System.cpp` / `system_posix.cpp` - Keep time functions (gettimeofday), clipboard (stub), registry (stub). Remove VCR mode.

- [ ] **Step 5:** Edit `LocalizedStringTable.cpp` - Simplify to English-only passthrough. Keep the ILocalize interface.

- [ ] **Step 6:** Edit `InputWin32.cpp` - Despite the name, this is the IInputInternal implementation. Make it cross-platform. Remove Windows IME code. Keep key/mouse event processing.

---

### Task 7: Strip engine deps from vgui_controls/

**Files:**
- Modify: ALL files in `vgui2/vgui_controls/*.cpp`
- Modify: ALL files in `vgui2/public/vgui_controls/*.h`

**Goal:** Controls depend on tier0/tier1 through includes. Point them at standalone headers. Remove ConVar refs, vprof, materialsystem includes.

- [ ] **Step 1:** Global search-replace in all vgui_controls: Remove `#include "tier0/vprof.h"`, `#include "tier0/minidump.h"`, all vprof/VPROF macro calls.

- [ ] **Step 2:** Remove `#include "tier1/convar.h"` and all ConVar/ConVarRef usage (only in consoledialog.cpp which we can skip).

- [ ] **Step 3:** Remove `#include <materialsystem/*>` - only used in Panel.cpp for debug overlay rendering. Guard with `#ifdef VGUI_USE_MATERIALSYSTEM`.

- [ ] **Step 4:** Remove `filesystem.h` includes from controls that don't need it (most - only FileOpenDialog/DirectorySelectDialog actually need it).

- [ ] **Step 5:** Fix `Panel.cpp` (8930 lines) - The big one. Remove vprof, materialsystem, minidump. Replace icommandline with standalone. Keep ALL input handling, message dispatch, animation, tooltip, paint logic.

- [ ] **Step 6:** Fix `controls.cpp` - Replace tier3 globals initialization with our standalone init. Keep locale setup.

- [ ] **Step 7:** Fix remaining controls one by one. Most only need memdbgon/memdbgoff removed and includes pointed to standalone.

- [ ] **Step 8:** Verify: All controls compile. Create test program that instantiates a Frame.

---

## Phase 3: CMake Build System

### Task 8: Create CMakeLists.txt for standalone vgui2

**Files:**
- Create: `vgui2/CMakeLists.txt`

- [ ] **Step 1:** Write CMakeLists.txt that:
  - Sets C++17 standard
  - Defines include paths: `standalone/`, `public/`, `src/`
  - Compiles all `standalone/tier1/*.cpp` as `vgui2_support` static lib
  - Compiles all `src/*.cpp` + `vgui_controls/*.cpp` as `vgui2` static lib
  - Links vgui2 against vgui2_support
  - Defines POSIX, LINUX, _LINUX macros on Linux
  - Sets -fPIC for shared library compatibility

- [ ] **Step 2:** Try to compile. Fix errors iteratively. This WILL take multiple rounds.

- [ ] **Step 3:** All compilation errors fixed, `libvgui2.a` produced.

---

## Phase 4: JNI Bridge + McSurface

### Task 9: Create McSurface (ISurface implementation)

**Files:**
- Create: `vgui-jni/src/mc_surface.h`
- Create: `vgui-jni/src/mc_surface.cpp`
- Create: `vgui-jni/src/render_cmd.h`

**Goal:** McSurface captures all ISurface draw calls into a RenderCmd array. Same pattern as Clay - host renders the commands.

- [ ] **Step 1:** Define RenderCmd structure. Extends existing Java RenderCmd with additional types:
  - CMD_RECTANGLE (1), CMD_BORDER (2), CMD_IMAGE (3), CMD_SCISSOR_START (4), CMD_SCISSOR_END (5), CMD_TEXT (6)
  - CMD_LINE (7) - for DrawLine/DrawPolyLine (used by borders, scrollbar sliders)
  - CMD_TEXTURED_RECT (8) - for DrawSetTexture + DrawTexturedRect (icons, images)
  - CMD_GRADIENT (9) - for DrawFilledRectFade
  - Alpha multiplier tracked as state, applied to all color values in emitted commands.

- [ ] **Step 2:** Implement McSurface core drawing - DrawSetColor stores current color (with alpha multiplier), DrawFilledRect emits CMD_RECTANGLE, DrawOutlinedRect emits CMD_BORDER, DrawLine emits CMD_LINE, DrawSetTextFont stores current font, DrawPrintText emits CMD_TEXT, DrawSetAlphaMultiplier/DrawGetAlphaMultiplier track alpha state.

- [ ] **Step 3:** Implement PushMakeCurrent/PopMakeCurrent - track panel coordinate offsets and clip rects via a stack. Emit CMD_SCISSOR_START/END. Transform local panel coords to absolute screen coords.

- [ ] **Step 4:** Implement SolveTraverse/PaintTraverse - delegate to VPanel tree traversal via g_pIPanel.

- [ ] **Step 5:** Implement font management via stb_truetype:
  - CreateFont returns integer handle
  - SetFontGlyphSet loads TTF via stb_truetype, stores stbtt_fontinfo per handle
  - GetCharABCwide queries stb_truetype for glyph metrics
  - GetFontTall returns ascent + descent from stb_truetype
  - GetTextSize iterates chars using stb_truetype metrics
  - Actual text rendering delegated to Java/NanoVG via CMD_TEXT

- [ ] **Step 6:** Implement texture management - CreateNewTextureID allocates IDs, DrawSetTextureRGBA stores RGBA data, DrawSetTextureFile loads from disk, DrawSetTexture binds current texture, DrawTexturedRect emits CMD_TEXTURED_RECT.

- [ ] **Step 7:** Implement GetScreenSize - returns dimensions passed from Java.

---

### Task 10: Create supporting interface implementations

**Files:**
- Create: `vgui-jni/src/mc_input.h` + `.cpp`
- Create: `vgui-jni/src/mc_system.h` + `.cpp`
- Create: `vgui-jni/src/mc_filesystem.h` + `.cpp`
- Create: `vgui-jni/src/mc_localize.h` + `.cpp`

- [ ] **Step 1:** McInput (IInputInternal) - Receives mouse/key events from Java, feeds them to VGUI2's input system. Track mouse position, button state, key state.

- [ ] **Step 2:** McSystem (ISystem) - getTimeMillis via clock_gettime. Stub clipboard/registry.

- [ ] **Step 3:** McFileSystem (IFileSystem) - Read files from disk (resources extracted from JAR). ReadFile/FileExists/ReadFileEx.

- [ ] **Step 4:** McLocalize (ILocalize) - Load a minimal English localization file, or implement Find() with a hardcoded lookup table for strings the server browser uses (e.g., "#ServerBrowser_Servers" -> "Servers"). For unknown keys, strip the "#" prefix and convert underscores to spaces as fallback.

---

### Task 11: Create JNI bridge

**Files:**
- Create: `vgui-jni/src/jni_bridge.cpp`
- Create: `vgui-jni/CMakeLists.txt`

**Goal:** JNI functions matching UiBridge.java native methods. Same pattern as clay-mod.

- [ ] **Step 1:** Implement `nativeInit(width, height)`:
  - Create McSurface, McInput, McSystem, McFileSystem, McLocalize
  - Initialize VGUI2 standalone (CVGui::Start)
  - Load SourceScheme.res
  - Create server browser panel
  - Return instance pointer as long

- [ ] **Step 2:** Implement `nativeRenderAndGetCommands(inst, w, h, mouseX, mouseY, mouseDown, scrollY, dt)`:
  - Feed input to McInput
  - Call CVGui::RunFrame()
  - Call ISurface::PaintTraverse(rootPanel)
  - Collect RenderCmd array from McSurface
  - Convert to Java List<RenderCmd> via JNI

- [ ] **Step 3:** Implement `nativeGetFontData()` - Return embedded Tahoma TTF.

- [ ] **Step 4:** Implement `nativeGetImageCount()` / `nativeGetImageData()` - Return scheme images.

- [ ] **Step 5:** Implement `nativeDestroy()` - Cleanup.

- [ ] **Step 6:** Write `CMakeLists.txt` - Find JNI, link against vgui2 static lib, produce `libpindour.so`.

---

## Phase 5: Server Browser + Steam Theme

### Task 12: Create SourceScheme.res (CS 1.6 / Steam dark-green theme)

**Files:**
- Create: `src/main/resources/vgui/resource/SourceScheme.res`

**Goal:** Exact CS 1.6 / old Steam UI color scheme. The iconic dark olive/green with orange highlights.

- [ ] **Step 1:** Write SourceScheme.res with authentic colors:
  ```
  "Scheme"
  {
      "Colors"
      {
          "ControlBG"             "76 88 68 255"
          "ControlDarkBG"         "40 46 34 255"
          "ControlText"           "216 222 211 255"
          "BrightControlText"     "255 255 255 255"
          "DisabledText"          "117 128 111 255"
          "DimListText"           "117 128 111 255"
          "LabelDimText"          "160 170 149 255"
          "ControlBorder"         "29 34 26 255"
          "HighlightBG"           "90 105 79 255"
          "SelectedBG"            "107 126 94 255"
          "ListBG"                "62 70 55 255"
          "TitleBarBG"            "90 105 79 255"
          "TitleBarText"          "255 255 255 255"
      }
      "Fonts"
      {
          "Default" { "name" "Tahoma" "tall" "12" "weight" "400" "antialias" "1" }
          "DefaultBold" { "name" "Tahoma" "tall" "12" "weight" "700" "antialias" "1" }
          "Title" { "name" "Tahoma" "tall" "16" "weight" "700" "antialias" "1" }
      }
      "Borders" { ... }
  }
  ```

---

### Task 13: Build the server browser panel

**Files:**
- Create: `vgui-jni/src/server_browser.h`
- Create: `vgui-jni/src/server_browser.cpp`

**Goal:** Authentic CS 1.6 server browser using real VGUI2 controls.

- [ ] **Step 1:** Create `CServerBrowserDialog` extending `vgui::Frame`. Title: "Servers". Size: 640x480. Centered.

- [ ] **Step 2:** Add PropertySheet with tabs: "Internet", "Favorites", "History", "Spectate", "LAN".

- [ ] **Step 3:** Add ListPanel as server list. Columns: "Server Name" (250px), "Map" (100px), "Players" (60px), "Latency" (60px), "Tags" (100px). Populate with fake data.

- [ ] **Step 4:** Add bottom buttons: "Connect", "Refresh All", "Add Server...". Source Engine button style with raised/lowered borders.

- [ ] **Step 5:** Add filter bar: TextEntry for "Map filter", ComboBox for "Game", CheckButton for "Has Users", "Is Not Full".

- [ ] **Step 6:** Add ProgressBar at bottom for "Querying servers... X/Y".

---

### Task 14: Update build.gradle and Java side

**Files:**
- Modify: `build.gradle`
- Modify: `src/main/java/club/pindour/event/render/RenderBridge.java`
- Modify: `src/main/java/club/pindour/event/world/TickBridge.java`
- Modify: `src/main/java/club/pindour/event/packet/PacketBridge.java`

**Goal:** Replace Rust build with CMake. Strip unused native methods from event bridges.

- [ ] **Step 1:** Update `build.gradle` - Replace `rustBuild` task with cmake task. Build vgui-jni which links vgui2.

- [ ] **Step 2:** Strip `RenderBridge.java` - Remove native methods (3D/2D rendering stays Java-side for now). Comment out native calls.

- [ ] **Step 3:** Strip `TickBridge.java` - Remove native tick call (VGUI2 ticks during render).

- [ ] **Step 4:** Strip `PacketBridge.java` - Remove native packet calls (not needed for UI test).

- [ ] **Step 5:** Verify: `./gradlew build` produces the mod JAR with the native library.

---

### Task 15: Integration test - launch VGUI2 inside Minecraft

- [ ] **Step 1:** Build the native library: `cd vgui-jni && cmake -B build && cmake --build build`

- [ ] **Step 2:** Copy `libpindour.so` to `src/main/resources/natives/linux/`

- [ ] **Step 3:** Build the mod: `./gradlew build`

- [ ] **Step 4:** Install in Minecraft, launch, press RIGHT_SHIFT

- [ ] **Step 5:** Verify: VGUI2 server browser appears with Steam green/dark theme, all controls render correctly (fonts, scrollbars, loading bar, buttons, tabs).

---

## Key Principles

1. **Preserve Valve code as-is where possible** - Only modify what must change for standalone operation
2. **Follow Valve conventions everywhere** - Comments, naming, brackets, spacing, method ordering
3. **ISurface is the contract** - Host provides rendering, VGUI2 provides UI logic
4. **stb_truetype for C++ font metrics** - Avoids JNI round-trips during layout
5. **Test incrementally** - Each phase should produce compilable output
6. **The look must be exact** - Same fonts (Tahoma), same colors, same borders, same scrollbars, loading bars, everything

## Parallelization Notes

- **Phase 1:** Tasks 1+2 can run in parallel. Task 3 depends on both. Task 4 depends on Task 1 only.
- **Phase 4:** Tasks 9+10 can run in parallel.
- **Task 12 (SourceScheme.res)** is pure data - can start any time.
- **Phase 2 Tasks 5+6** can partially overlap once tier0/tier1 standalone headers are done.
