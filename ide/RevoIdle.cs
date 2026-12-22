using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows.Forms;

namespace RevoIdle
{
    public class EditorTab
    {
        public TabPage Page;
        public RichTextBox Editor;
        public Panel Gutter;
        public string FilePath;
        public bool IsDirty;
        public HashSet<int> ErrorLines = new HashSet<int>();
    }

    public class MainForm : Form
    {
        [DllImport("dwmapi.dll")]
        private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

        // Obsidian Black & Metallic Gold Palette
        private static readonly Color BgChrome = Color.FromArgb(10, 10, 12);
        private static readonly Color BgEditor = Color.FromArgb(14, 14, 18);
        private static readonly Color BgConsole = Color.FromArgb(8, 8, 10);
        private static readonly Color BgGutter = Color.FromArgb(18, 17, 15);
        private static readonly Color BgErrorLine = Color.FromArgb(52, 20, 22);
        private static readonly Color Gold = Color.FromArgb(212, 175, 55);
        private static readonly Color GoldBright = Color.FromArgb(240, 199, 94);
        private static readonly Color GoldMuted = Color.FromArgb(166, 142, 74);
        private static readonly Color BorderDark = Color.FromArgb(50, 44, 28);
        private static readonly Color TextPrimary = Color.FromArgb(236, 232, 222);
        private static readonly Color TextMuted = Color.FromArgb(132, 128, 118);
        private static readonly Color TextString = Color.FromArgb(198, 214, 158);
        private static readonly Color TextNumber = Color.FromArgb(230, 162, 82);
        private static readonly Color TextType = Color.FromArgb(228, 212, 168);
        private static readonly Color TextError = Color.FromArgb(239, 132, 122);
        private static readonly Color TextOk = Color.FromArgb(134, 214, 158);

        private static readonly Encoding Utf8NoBom = new UTF8Encoding(false);

        private static readonly string[] AutocompleteWords = new string[] {
            "remember", "define", "as", "update", "to", "by", "adding", "subtracting",
            "multiplying", "dividing", "show", "ask", "with", "if", "otherwise", "repeat",
            "times", "for", "each", "in", "from", "step", "while", "match", "case", "break", "continue",
            "return", "create", "function", "called", "using", "returns", "try", "catch",
            "finally", "throw", "import", "export", "class", "extends", "constructor",
            "new", "this", "async", "await", "plus", "minus", "multiplied", "divided",
            "remainder", "of", "is", "not", "equal", "greater", "less", "than", "at",
            "least", "most", "and", "or", "true", "false", "null",
            "Integer", "Number", "Text", "Character", "Boolean", "List", "Map", "Any", "Error",
            "length", "to_text", "to_integer", "to_number", "type_of", "push", "pop",
            "keys", "values", "contains", "range", "reverse", "sort", "slice",
            "uppercase", "lowercase", "trim", "split", "join", "replace", "starts_with",
            "ends_with", "substring", "abs", "sqrt", "floor", "ceil", "round", "min",
            "max", "pow", "sin", "cos", "unix_timestamp_ms", "json_parse", "json_stringify",
            "path_join", "path_exists", "file_read", "file_write",
            "file_append", "file_write_atomic", "file_delete", "dir_list", "env_get",
            "random_int", "random_number", "date_today", "datetime_now",
            "csv_parse", "csv_stringify", "http_get",
            "unique", "zip", "base64_encode", "base64_decode", "sha256",
            "constant_time_eq", "is_safe_url",
            "list_sum", "list_avg", "flatten", "chunk", "task_sleep"
        };

        private static readonly Regex KeywordsRegex = new Regex(
            @"\b(remember|define|as|update|set|to|by|adding|subtracting|multiplying|dividing|show|ask|with|if|otherwise|repeat|times|for|each|in|from|step|while|break|continue|return|create|function|called|using|returns|try|catch|finally|throw|import|export|class|extends|implements|interface|constructor|new|this|super|async|await)\b",
            RegexOptions.Compiled);
        private static readonly Regex OpsRegex = new Regex(
            @"\b(plus|minus|multiplied|divided|remainder|of|is|not|equal|greater|less|than|at|least|most|and|or|true|false|null)\b",
            RegexOptions.Compiled);
        private static readonly Regex TypesRegex = new Regex(
            @"\b(Integer|Number|Text|Character|Boolean|Null|List|Map|Any|Error)\b",
            RegexOptions.Compiled);
        private static readonly Regex StringsRegex = new Regex(
            "\"([^\"\\\\]|\\\\.)*\"",
            RegexOptions.Compiled);
        private static readonly Regex CommentsRegex = new Regex(
            @"(#|//).*$",
            RegexOptions.Compiled | RegexOptions.Multiline);
        private static readonly Regex NumbersRegex = new Regex(
            @"\b[0-9]+(\.[0-9]+)?\b",
            RegexOptions.Compiled);
        private static readonly Regex ErrorLineRegex = new Regex(
            @":(\d+):\d+",
            RegexOptions.Compiled);

        private TabControl tabs;
        private List<EditorTab> openTabs = new List<EditorTab>();
        private RichTextBox output;
        private TextBox stdinBox;
        private Label stopLink;
        private ToolStripStatusLabel statusLabel;
        private ToolStripStatusLabel lintLabel;
        private ToolStripStatusLabel fileLabel;
        private ListBox acPopup;
        private System.Windows.Forms.Timer highlightTimer;
        private System.Windows.Forms.Timer checkTimer;
        private Process runningProc;
        private string revoExe;
        private string installRoot;
        private bool isHighlighting = false;
        private int acWordStart = 0;

        public MainForm(string initialFile)
        {
            string exeDir = AppDomain.CurrentDomain.BaseDirectory;
            installRoot = Directory.GetParent(exeDir.TrimEnd('\\', '/')).FullName;
            string siblingRevo = Path.Combine(exeDir, "revo.exe");
            revoExe = File.Exists(siblingRevo) ? siblingRevo : "revo.exe";

            Text = "REVOLANG IDLE — Untitled.revo";
            Width = 1120;
            Height = 720;
            MinimumSize = new Size(760, 500);
            StartPosition = FormStartPosition.CenterScreen;
            BackColor = BgChrome;
            ForeColor = TextPrimary;
            KeyPreview = true;

            try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch { }

            BuildSingleCleanMenu();
            BuildEditorLayout();
            BuildAutocompletePopup();

            highlightTimer = new System.Windows.Forms.Timer { Interval = 160 };
            highlightTimer.Tick += (s, e) =>
            {
                highlightTimer.Stop();
                ApplySyntaxHighlighting(ActiveTab);
            };

            checkTimer = new System.Windows.Forms.Timer { Interval = 750 };
            checkTimer.Tick += (s, e) =>
            {
                checkTimer.Stop();
                RunLiveCheck(ActiveTab);
            };

            if (!string.IsNullOrEmpty(initialFile) && File.Exists(initialFile))
            {
                OpenTab(initialFile, File.ReadAllText(initialFile, Encoding.UTF8));
            }
            else
            {
                string welcome =
                    "# Welcome to REVOLANG IDLE\n" +
                    "# F5 Run  |  F6 Bytecode VM  |  Ctrl+Space Autocomplete  |  Ctrl+T New Tab\n\n" +
                    "remember language as \"REVOLANG\"\n" +
                    "show \"Welcome to \" plus language\n\n" +
                    "remember count as 1\n" +
                    "while count is at most 3 {\n" +
                    "    show \"Count: \" plus to_text(count)\n" +
                    "    update count by adding 1\n" +
                    "}\n";
                OpenTab(null, welcome);
            }

            FormClosing += MainForm_FormClosing;
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            ApplyDarkTitleBar(Handle);
        }

        public static void ApplyDarkTitleBar(IntPtr handle)
        {
            try
            {
                int useDark = 1;
                // DWMWA_USE_IMMERSIVE_DARK_MODE (20 on Win11 / Win10 20H1+, 19 on older Win10)
                if (DwmSetWindowAttribute(handle, 20, ref useDark, sizeof(int)) != 0)
                {
                    DwmSetWindowAttribute(handle, 19, ref useDark, sizeof(int));
                }
            }
            catch { }
        }

        private EditorTab ActiveTab
        {
            get
            {
                if (tabs == null || tabs.SelectedTab == null) return null;
                return tabs.SelectedTab.Tag as EditorTab;
            }
        }

        private void BuildSingleCleanMenu()
        {
            var menu = new MenuStrip
            {
                BackColor = BgChrome,
                ForeColor = TextPrimary,
                Font = new Font("Segoe UI", 9.5f),
                Padding = new Padding(8, 4, 8, 4),
                Renderer = new ObsidianMenuRenderer()
            };

            var fileMenu = new ToolStripMenuItem("File");
            fileMenu.DropDownItems.Add(new ToolStripMenuItem("New Tab", null, (s, e) => OpenTab(null, "")) { ShortcutKeys = Keys.Control | Keys.T });
            fileMenu.DropDownItems.Add(new ToolStripMenuItem("Open...", null, (s, e) => OpenFile()) { ShortcutKeys = Keys.Control | Keys.O });
            fileMenu.DropDownItems.Add(new ToolStripMenuItem("Save", null, (s, e) => SaveFile(ActiveTab)) { ShortcutKeys = Keys.Control | Keys.S });
            fileMenu.DropDownItems.Add(new ToolStripMenuItem("Save As...", null, (s, e) => SaveFileAs(ActiveTab)));
            fileMenu.DropDownItems.Add(new ToolStripMenuItem("Close Tab", null, (s, e) => CloseTab(ActiveTab)) { ShortcutKeys = Keys.Control | Keys.W });
            fileMenu.DropDownItems.Add(new ToolStripSeparator());
            fileMenu.DropDownItems.Add(new ToolStripMenuItem("Exit", null, (s, e) => Close()));

            var runMenu = new ToolStripMenuItem("Run");
            runMenu.DropDownItems.Add(new ToolStripMenuItem("Run Program (Interpreter)", null, (s, e) => RunCurrent("ast")) { ShortcutKeys = Keys.F5 });
            runMenu.DropDownItems.Add(new ToolStripMenuItem("Run on Bytecode VM", null, (s, e) => RunCurrent("vm")) { ShortcutKeys = Keys.F6 });
            runMenu.DropDownItems.Add(new ToolStripSeparator());
            runMenu.DropDownItems.Add(new ToolStripMenuItem("Check Syntax & Types", null, (s, e) => RunTool("check")) { ShortcutKeys = Keys.F7 });
            runMenu.DropDownItems.Add(new ToolStripMenuItem("Lint Code", null, (s, e) => RunTool("lint")) { ShortcutKeys = Keys.F8 });
            runMenu.DropDownItems.Add(new ToolStripMenuItem("Format Code", null, (s, e) => FormatCurrent()) { ShortcutKeys = Keys.Control | Keys.Shift | Keys.F });
            runMenu.DropDownItems.Add(new ToolStripSeparator());
            runMenu.DropDownItems.Add(new ToolStripMenuItem("Build Native Executable (.exe)...", null, (s, e) => BuildNative()) { ShortcutKeys = Keys.F9 });
            runMenu.DropDownItems.Add(new ToolStripMenuItem("Open Interactive Shell (REPL)", null, (s, e) => LaunchRepl()));

            var examplesMenu = new ToolStripMenuItem("Examples");
            string exDir = Path.Combine(installRoot, "examples");
            if (!Directory.Exists(exDir)) exDir = Path.Combine(Directory.GetCurrentDirectory(), "examples");
            if (Directory.Exists(exDir))
            {
                foreach (string f in Directory.GetFiles(exDir, "*.revo"))
                {
                    string filePath = f;
                    examplesMenu.DropDownItems.Add(Path.GetFileName(f), null, (s, e) =>
                        OpenTab(filePath, File.ReadAllText(filePath, Encoding.UTF8)));
                }
            }
            else
            {
                examplesMenu.DropDownItems.Add("(No examples found)").Enabled = false;
            }

            var helpMenu = new ToolStripMenuItem("Help");
            helpMenu.DropDownItems.Add("Complete Programming Guide", null, (s, e) => OpenDoc("REVOLANG-COMPLETE-GUIDE.md"));
            helpMenu.DropDownItems.Add("CLI Reference", null, (s, e) => OpenDoc("cli-reference.md"));
            helpMenu.DropDownItems.Add("Stdlib Reference", null, (s, e) => OpenDoc("stdlib-reference.md"));
            helpMenu.DropDownItems.Add("GitHub — techabbayi", null, (s, e) =>
            {
                try { Process.Start(new ProcessStartInfo("https://github.com/techabbayi") { UseShellExecute = true }); }
                catch { }
            });
            helpMenu.DropDownItems.Add(new ToolStripSeparator());
            helpMenu.DropDownItems.Add("About REVOLANG IDLE", null, (s, e) =>
            {
                using (var about = new AboutDialog())
                {
                    about.ShowDialog(this);
                }
            });

            var quickRun = new ToolStripMenuItem("▶  Run (F5)")
            {
                Alignment = ToolStripItemAlignment.Right,
                ForeColor = GoldBright,
                Font = new Font("Segoe UI", 9.5f, FontStyle.Bold)
            };
            quickRun.Click += (s, e) => RunCurrent("ast");

            menu.Items.AddRange(new ToolStripItem[] { fileMenu, runMenu, examplesMenu, helpMenu, quickRun });

            foreach (ToolStripItem topItem in menu.Items)
            {
                var mi = topItem as ToolStripMenuItem;
                if (mi == null) continue;
                if (topItem != quickRun) mi.ForeColor = TextPrimary;
                mi.DropDown.BackColor = BgEditor;
                mi.DropDown.ForeColor = TextPrimary;
                mi.DropDown.Renderer = new ObsidianMenuRenderer();
                foreach (ToolStripItem sub in mi.DropDownItems)
                {
                    sub.ForeColor = TextPrimary;
                    sub.BackColor = BgEditor;
                }
            }
            MainMenuStrip = menu;

            var goldLine = new Panel { Dock = DockStyle.Top, Height = 1, BackColor = Gold };
            Controls.Add(goldLine);
            Controls.Add(menu);
        }

        private void BuildEditorLayout()
        {
            var split = new SplitContainer
            {
                Dock = DockStyle.Fill,
                Orientation = Orientation.Horizontal,
                SplitterDistance = 425,
                SplitterWidth = 3,
                BackColor = BorderDark
            };

            tabs = new TabControl
            {
                Dock = DockStyle.Fill,
                DrawMode = TabDrawMode.OwnerDrawFixed,
                SizeMode = TabSizeMode.Normal,
                ItemSize = new Size(150, 28),
                Padding = new Point(12, 4)
            };
            tabs.DrawItem += Tabs_DrawItem;
            tabs.SelectedIndexChanged += (s, e) =>
            {
                HideAutocomplete();
                UpdateTitle();
                UpdateCursorStatus();
                RunLiveCheck(ActiveTab);
            };
            split.Panel1.Controls.Add(tabs);

            // Output console + interactive stdin bar
            var outPanel = new Panel { Dock = DockStyle.Fill, BackColor = BgConsole };
            var outHeader = new Panel { Dock = DockStyle.Top, Height = 28, BackColor = BgGutter };
            var outTitle = new Label
            {
                Text = "OUTPUT",
                Dock = DockStyle.Left,
                Width = 90,
                TextAlign = ContentAlignment.MiddleLeft,
                Padding = new Padding(12, 0, 0, 0),
                ForeColor = GoldMuted,
                Font = new Font("Segoe UI", 8.25f, FontStyle.Bold)
            };
            var clearLink = new Label
            {
                Text = "Clear",
                Dock = DockStyle.Right,
                Width = 56,
                TextAlign = ContentAlignment.MiddleCenter,
                ForeColor = TextMuted,
                Cursor = Cursors.Hand,
                Font = new Font("Segoe UI", 8.25f)
            };
            clearLink.MouseEnter += (s, e) => clearLink.ForeColor = GoldBright;
            clearLink.MouseLeave += (s, e) => clearLink.ForeColor = TextMuted;
            clearLink.Click += (s, e) => output.Clear();

            stopLink = new Label
            {
                Text = "Stop",
                Dock = DockStyle.Right,
                Width = 50,
                TextAlign = ContentAlignment.MiddleCenter,
                ForeColor = TextError,
                Cursor = Cursors.Hand,
                Visible = false,
                Font = new Font("Segoe UI", 8.25f, FontStyle.Bold)
            };
            stopLink.Click += (s, e) => StopRunningProcess();

            var outTopBorder = new Panel { Dock = DockStyle.Bottom, Height = 1, BackColor = BorderDark };
            outHeader.Controls.Add(outTitle);
            outHeader.Controls.Add(stopLink);
            outHeader.Controls.Add(clearLink);
            outHeader.Controls.Add(outTopBorder);

            // Interactive stdin panel at bottom of output console
            var stdinBar = new Panel { Dock = DockStyle.Bottom, Height = 30, BackColor = BgGutter };
            var stdinTopLine = new Panel { Dock = DockStyle.Top, Height = 1, BackColor = BorderDark };
            var stdinPrompt = new Label
            {
                Text = "stdin >",
                Dock = DockStyle.Left,
                Width = 60,
                TextAlign = ContentAlignment.MiddleRight,
                Padding = new Padding(0, 0, 6, 0),
                ForeColor = GoldMuted,
                Font = new Font("Consolas", 9.5f, FontStyle.Bold)
            };
            stdinBox = new TextBox
            {
                Dock = DockStyle.Fill,
                BackColor = BgConsole,
                ForeColor = TextPrimary,
                BorderStyle = BorderStyle.None,
                Font = new Font("Consolas", 10f)
            };
            var stdinPad = new Panel { Dock = DockStyle.Fill, BackColor = BgConsole, Padding = new Padding(6, 6, 6, 4) };
            stdinPad.Controls.Add(stdinBox);

            var sendBtn = new Label
            {
                Text = "Send",
                Dock = DockStyle.Right,
                Width = 56,
                TextAlign = ContentAlignment.MiddleCenter,
                ForeColor = GoldBright,
                Cursor = Cursors.Hand,
                Font = new Font("Segoe UI", 8.5f, FontStyle.Bold)
            };
            sendBtn.Click += (s, e) => SendStdinLine();
            stdinBox.KeyDown += (s, e) =>
            {
                if (e.KeyCode == Keys.Enter)
                {
                    e.SuppressKeyPress = true;
                    SendStdinLine();
                }
            };
            stdinBar.Controls.Add(stdinPad);
            stdinBar.Controls.Add(stdinPrompt);
            stdinBar.Controls.Add(sendBtn);
            stdinBar.Controls.Add(stdinTopLine);

            var outPad = new Panel { Dock = DockStyle.Fill, BackColor = BgConsole, Padding = new Padding(12, 8, 10, 6) };
            output = new RichTextBox
            {
                Dock = DockStyle.Fill,
                ReadOnly = true,
                BackColor = BgConsole,
                ForeColor = TextPrimary,
                Font = new Font("Consolas", 10.5f),
                BorderStyle = BorderStyle.None
            };
            outPad.Controls.Add(output);
            outPanel.Controls.Add(outPad);
            outPanel.Controls.Add(stdinBar);
            outPanel.Controls.Add(outHeader);
            split.Panel2.Controls.Add(outPanel);

            var status = new StatusStrip
            {
                BackColor = BgChrome,
                ForeColor = GoldMuted,
                SizingGrip = false,
                Padding = new Padding(8, 2, 10, 2)
            };
            status.Renderer = new ObsidianMenuRenderer();
            statusLabel = new ToolStripStatusLabel("Ready")
            {
                Spring = true,
                TextAlign = ContentAlignment.MiddleLeft,
                ForeColor = TextMuted
            };
            lintLabel = new ToolStripStatusLabel("")
            {
                ForeColor = TextOk
            };
            fileLabel = new ToolStripStatusLabel("Ln 1, Col 1  |  REVOLANG v0.1.0")
            {
                ForeColor = GoldMuted
            };
            status.Items.AddRange(new ToolStripItem[] { statusLabel, lintLabel, fileLabel });

            var statusTopBorder = new Panel { Dock = DockStyle.Bottom, Height = 1, BackColor = BorderDark };

            Controls.Add(split);
            Controls.Add(statusTopBorder);
            Controls.Add(status);
            split.BringToFront();
        }

        private void BuildAutocompletePopup()
        {
            acPopup = new ListBox
            {
                Visible = false,
                Width = 220,
                Height = 150,
                BackColor = Color.FromArgb(20, 19, 16),
                ForeColor = TextPrimary,
                BorderStyle = BorderStyle.FixedSingle,
                Font = new Font("Consolas", 10f)
            };
            acPopup.DoubleClick += (s, e) => InsertAutocompleteSelection();
            acPopup.KeyDown += (s, e) =>
            {
                if (e.KeyCode == Keys.Enter || e.KeyCode == Keys.Tab)
                {
                    e.SuppressKeyPress = true;
                    InsertAutocompleteSelection();
                }
                else if (e.KeyCode == Keys.Escape)
                {
                    HideAutocomplete();
                }
            };
            Controls.Add(acPopup);
        }

        private void Tabs_DrawItem(object sender, DrawItemEventArgs e)
        {
            TabPage page = tabs.TabPages[e.Index];
            bool selected = (e.Index == tabs.SelectedIndex);
            Rectangle rect = e.Bounds;
            using (var bg = new SolidBrush(selected ? BgEditor : BgChrome))
            {
                e.Graphics.FillRectangle(bg, rect);
            }
            if (selected)
            {
                using (var pen = new Pen(Gold, 2))
                {
                    e.Graphics.DrawLine(pen, rect.Left, rect.Bottom - 1, rect.Right, rect.Bottom - 1);
                }
            }
            using (var border = new Pen(BorderDark))
            {
                e.Graphics.DrawLine(border, rect.Right - 1, rect.Top + 4, rect.Right - 1, rect.Bottom - 4);
            }
            TextRenderer.DrawText(
                e.Graphics,
                page.Text,
                new Font("Segoe UI", 9f, selected ? FontStyle.Bold : FontStyle.Regular),
                rect,
                selected ? GoldBright : TextMuted,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis);
        }

        private void OpenTab(string filePath, string content)
        {
            if (!string.IsNullOrEmpty(filePath))
            {
                foreach (var existing in openTabs)
                {
                    if (string.Equals(existing.FilePath, filePath, StringComparison.OrdinalIgnoreCase))
                    {
                        tabs.SelectedTab = existing.Page;
                        return;
                    }
                }
            }

            string title = string.IsNullOrEmpty(filePath) ? "Untitled.revo" : Path.GetFileName(filePath);
            var page = new TabPage(title) { BackColor = BgEditor };
            var container = new Panel { Dock = DockStyle.Fill, BackColor = BgEditor };
            var gutter = new Panel { Dock = DockStyle.Left, Width = 46, BackColor = BgGutter };
            var gutterBorder = new Panel { Dock = DockStyle.Left, Width = 1, BackColor = BorderDark };
            var editorPad = new Panel { Dock = DockStyle.Fill, BackColor = BgEditor, Padding = new Padding(12, 10, 10, 8) };
            var editor = new RichTextBox
            {
                Dock = DockStyle.Fill,
                BackColor = BgEditor,
                ForeColor = TextPrimary,
                Font = new Font("Consolas", 11.5f),
                BorderStyle = BorderStyle.None,
                AcceptsTab = true,
                WordWrap = false,
                Text = content
            };

            var tab = new EditorTab
            {
                Page = page,
                Editor = editor,
                Gutter = gutter,
                FilePath = filePath,
                IsDirty = false
            };
            page.Tag = tab;

            gutter.Paint += (s, e) => PaintGutter(tab, e.Graphics);
            editor.VScroll += (s, e) => gutter.Invalidate();
            editor.SelectionChanged += (s, e) => UpdateCursorStatus();
            editor.TextChanged += (s, e) =>
            {
                gutter.Invalidate();
                if (isHighlighting) return;
                tab.IsDirty = true;
                UpdateTabTitle(tab);
                highlightTimer.Stop();
                highlightTimer.Start();
                checkTimer.Stop();
                checkTimer.Start();
            };
            editor.KeyDown += (s, e) => HandleEditorKeyDown(tab, e);

            editorPad.Controls.Add(editor);
            container.Controls.Add(editorPad);
            container.Controls.Add(gutterBorder);
            container.Controls.Add(gutter);
            page.Controls.Add(container);

            tabs.TabPages.Add(page);
            openTabs.Add(tab);
            tabs.SelectedTab = page;

            ApplySyntaxHighlighting(tab);
            UpdateTitle();
            UpdateCursorStatus();
        }

        private void CloseTab(EditorTab tab)
        {
            if (tab == null) return;
            if (!ConfirmDiscardTab(tab)) return;
            tabs.TabPages.Remove(tab.Page);
            openTabs.Remove(tab);
            if (openTabs.Count == 0)
            {
                OpenTab(null, "");
            }
            UpdateTitle();
        }

        private void HandleEditorKeyDown(EditorTab tab, KeyEventArgs e)
        {
            if (e.Control && e.KeyCode == Keys.Space)
            {
                e.SuppressKeyPress = true;
                ShowAutocomplete(tab);
                return;
            }
            if (acPopup.Visible)
            {
                if (e.KeyCode == Keys.Down && acPopup.SelectedIndex < acPopup.Items.Count - 1)
                {
                    e.SuppressKeyPress = true;
                    acPopup.SelectedIndex++;
                }
                else if (e.KeyCode == Keys.Up && acPopup.SelectedIndex > 0)
                {
                    e.SuppressKeyPress = true;
                    acPopup.SelectedIndex--;
                }
                else if (e.KeyCode == Keys.Enter || e.KeyCode == Keys.Tab)
                {
                    e.SuppressKeyPress = true;
                    InsertAutocompleteSelection();
                }
                else if (e.KeyCode == Keys.Escape)
                {
                    e.SuppressKeyPress = true;
                    HideAutocomplete();
                }
            }
        }

        private void ShowAutocomplete(EditorTab tab)
        {
            if (tab == null) return;
            var ed = tab.Editor;
            int caret = ed.SelectionStart;
            int start = caret;
            while (start > 0 && (char.IsLetterOrDigit(ed.Text[start - 1]) || ed.Text[start - 1] == '_'))
            {
                start--;
            }
            acWordStart = start;
            string prefix = ed.Text.Substring(start, caret - start);

            acPopup.Items.Clear();
            foreach (string word in AutocompleteWords)
            {
                if (prefix.Length == 0 || word.StartsWith(prefix, StringComparison.OrdinalIgnoreCase))
                {
                    acPopup.Items.Add(word);
                }
            }
            if (acPopup.Items.Count == 0)
            {
                HideAutocomplete();
                return;
            }
            acPopup.SelectedIndex = 0;

            Point caretPos = ed.GetPositionFromCharIndex(caret);
            Point screenPt = ed.PointToScreen(new Point(caretPos.X, caretPos.Y + ed.Font.Height + 2));
            Point formPt = PointToClient(screenPt);
            acPopup.Left = Math.Max(10, Math.Min(formPt.X, ClientSize.Width - acPopup.Width - 10));
            acPopup.Top = Math.Max(30, Math.Min(formPt.Y, ClientSize.Height - acPopup.Height - 30));
            acPopup.Visible = true;
            acPopup.BringToFront();
        }

        private void InsertAutocompleteSelection()
        {
            var tab = ActiveTab;
            if (tab == null || !acPopup.Visible || acPopup.SelectedItem == null) return;
            string chosen = acPopup.SelectedItem.ToString();
            var ed = tab.Editor;
            int caret = ed.SelectionStart;
            ed.Select(acWordStart, caret - acWordStart);
            ed.SelectedText = chosen;
            HideAutocomplete();
            ed.Focus();
        }

        private void HideAutocomplete()
        {
            if (acPopup != null) acPopup.Visible = false;
        }

        private void PaintGutter(EditorTab tab, Graphics g)
        {
            g.Clear(BgGutter);
            if (tab == null || tab.Editor == null) return;
            var ed = tab.Editor;
            int firstIdx = ed.GetCharIndexFromPosition(new Point(2, 2));
            int firstLine = ed.GetLineFromCharIndex(firstIdx);
            int lineHeight = ed.Font.Height;
            Point firstPos = ed.GetPositionFromCharIndex(ed.GetFirstCharIndexFromLine(firstLine));
            int y = firstPos.Y + 10;
            int totalLines = Math.Max(1, ed.Lines.Length);

            using (var normalBrush = new SolidBrush(Color.FromArgb(110, 104, 88)))
            using (var errBrush = new SolidBrush(TextError))
            using (var errBg = new SolidBrush(BgErrorLine))
            using (var font = new Font("Consolas", 9.5f))
            {
                for (int i = firstLine; i < totalLines && y < tab.Gutter.Height; i++)
                {
                    int lineNum = i + 1;
                    bool isErr = tab.ErrorLines.Contains(lineNum);
                    if (isErr)
                    {
                        g.FillRectangle(errBg, 0, y, tab.Gutter.Width, lineHeight);
                    }
                    string num = lineNum.ToString();
                    SizeF sz = g.MeasureString(num, font);
                    g.DrawString(num, font, isErr ? errBrush : normalBrush, tab.Gutter.Width - sz.Width - 6, y);
                    y += lineHeight;
                }
            }
        }

        private void ApplySyntaxHighlighting(EditorTab tab)
        {
            if (tab == null || isHighlighting || tab.Editor.TextLength > 50000) return;
            var ed = tab.Editor;
            isHighlighting = true;
            int selStart = ed.SelectionStart;
            int selLen = ed.SelectionLength;

            ed.SuspendLayout();
            ed.SelectAll();
            ed.SelectionColor = TextPrimary;
            ed.SelectionBackColor = BgEditor;

            ColorMatches(ed, NumbersRegex, TextNumber);
            ColorMatches(ed, TypesRegex, TextType);
            ColorMatches(ed, OpsRegex, GoldMuted);
            ColorMatches(ed, KeywordsRegex, GoldBright);
            ColorMatches(ed, StringsRegex, TextString);
            ColorMatches(ed, CommentsRegex, TextMuted);

            // Highlight real-time error lines subtly in crimson
            foreach (int lineNum in tab.ErrorLines)
            {
                int idx = lineNum - 1;
                if (idx >= 0 && idx < ed.Lines.Length)
                {
                    int start = ed.GetFirstCharIndexFromLine(idx);
                    int len = ed.Lines[idx].Length;
                    if (start >= 0 && len > 0)
                    {
                        ed.Select(start, len);
                        ed.SelectionBackColor = BgErrorLine;
                    }
                }
            }

            ed.Select(selStart, selLen);
            ed.ResumeLayout();
            isHighlighting = false;
            tab.Gutter.Invalidate();
        }

        private static void ColorMatches(RichTextBox ed, Regex regex, Color color)
        {
            foreach (Match m in regex.Matches(ed.Text))
            {
                ed.Select(m.Index, m.Length);
                ed.SelectionColor = color;
            }
        }

        private void RunLiveCheck(EditorTab tab)
        {
            if (tab == null) return;
            string tmp = Path.Combine(Path.GetTempPath(), "revo_idle_live_check.revo");
            string textSnapshot = tab.Editor.Text;
            ThreadPool.QueueUserWorkItem(_ =>
            {
                try
                {
                    File.WriteAllText(tmp, textSnapshot, Utf8NoBom);
                    var psi = new ProcessStartInfo(revoExe, "check \"" + tmp + "\"")
                    {
                        UseShellExecute = false,
                        RedirectStandardOutput = true,
                        RedirectStandardError = true,
                        CreateNoWindow = true,
                        StandardErrorEncoding = Encoding.UTF8
                    };
                    using (var p = Process.Start(psi))
                    {
                        string err = p.StandardError.ReadToEnd();
                        p.WaitForExit();
                        var found = new HashSet<int>();
                        foreach (Match m in ErrorLineRegex.Matches(err))
                        {
                            int ln;
                            if (int.TryParse(m.Groups[1].Value, out ln)) found.Add(ln);
                        }
                        if (IsHandleCreated && !IsDisposed)
                        {
                            BeginInvoke((Action)(() =>
                            {
                                if (tab != ActiveTab) return;
                                tab.ErrorLines = found;
                                if (found.Count == 0 && p.ExitCode == 0)
                                {
                                    lintLabel.Text = "✓ OK";
                                    lintLabel.ForeColor = TextOk;
                                }
                                else
                                {
                                    lintLabel.Text = string.Format("⚠ {0} error line(s)", Math.Max(1, found.Count));
                                    lintLabel.ForeColor = TextError;
                                }
                                ApplySyntaxHighlighting(tab);
                            }));
                        }
                    }
                }
                catch { }
            });
        }

        private void UpdateCursorStatus()
        {
            var tab = ActiveTab;
            if (tab == null) return;
            var ed = tab.Editor;
            int idx = ed.SelectionStart;
            int line = ed.GetLineFromCharIndex(idx);
            int col = idx - ed.GetFirstCharIndexFromLine(line);
            fileLabel.Text = string.Format("Ln {0}, Col {1}  |  REVOLANG v0.1.0", line + 1, col + 1);
        }

        private string EnsureTempOrSavedFile(EditorTab tab)
        {
            if (tab == null) return "";
            if (!string.IsNullOrEmpty(tab.FilePath))
            {
                File.WriteAllText(tab.FilePath, tab.Editor.Text, Utf8NoBom);
                tab.IsDirty = false;
                UpdateTabTitle(tab);
                UpdateTitle();
                return tab.FilePath;
            }
            string tmp = Path.Combine(Path.GetTempPath(), "revo_idle_scratch.revo");
            File.WriteAllText(tmp, tab.Editor.Text, Utf8NoBom);
            return tmp;
        }

        private void RunCurrent(string engine)
        {
            var tab = ActiveTab;
            if (tab == null) return;
            string file = EnsureTempOrSavedFile(tab);
            ExecRevoAsync("run --engine " + engine + " \"" + file + "\"", "Running (" + engine.ToUpper() + ")...");
        }

        private void RunTool(string subcmd)
        {
            var tab = ActiveTab;
            if (tab == null) return;
            string file = EnsureTempOrSavedFile(tab);
            ExecRevoAsync(subcmd + " \"" + file + "\"", "Running " + subcmd + "...");
        }

        private void ExecRevoAsync(string args, string statusText)
        {
            StopRunningProcess();
            output.Clear();
            statusLabel.Text = statusText;
            stopLink.Visible = true;
            var sw = Stopwatch.StartNew();

            try
            {
                var psi = new ProcessStartInfo(revoExe, args)
                {
                    UseShellExecute = false,
                    RedirectStandardInput = true,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true,
                    CreateNoWindow = true,
                    StandardOutputEncoding = Encoding.UTF8,
                    StandardErrorEncoding = Encoding.UTF8
                };
                var p = new Process { StartInfo = psi, EnableRaisingEvents = true };
                p.OutputDataReceived += (s, e) =>
                {
                    if (e.Data != null && IsHandleCreated && !IsDisposed)
                    {
                        BeginInvoke((Action)(() =>
                        {
                            output.SelectionColor = GoldBright;
                            output.AppendText(e.Data + "\n");
                            output.ScrollToCaret();
                        }));
                    }
                };
                p.ErrorDataReceived += (s, e) =>
                {
                    if (e.Data != null && IsHandleCreated && !IsDisposed)
                    {
                        BeginInvoke((Action)(() =>
                        {
                            output.SelectionColor = TextError;
                            output.AppendText(e.Data + "\n");
                            output.ScrollToCaret();
                        }));
                    }
                };
                p.Exited += (s, e) =>
                {
                    sw.Stop();
                    if (IsHandleCreated && !IsDisposed)
                    {
                        BeginInvoke((Action)(() =>
                        {
                            stopLink.Visible = false;
                            statusLabel.Text = string.Format("Finished (exit {0})  ·  {1} ms", p.ExitCode, sw.ElapsedMilliseconds);
                            runningProc = null;
                        }));
                    }
                };
                runningProc = p;
                p.Start();
                p.BeginOutputReadLine();
                p.BeginErrorReadLine();
            }
            catch (Exception ex)
            {
                stopLink.Visible = false;
                output.SelectionColor = TextError;
                output.AppendText("Failed to launch revo.exe: " + ex.Message + "\n");
                statusLabel.Text = "Error launching revo.exe";
            }
        }

        private void SendStdinLine()
        {
            string line = stdinBox.Text;
            stdinBox.Clear();
            if (runningProc != null && !runningProc.HasExited)
            {
                try
                {
                    runningProc.StandardInput.WriteLine(line);
                    runningProc.StandardInput.Flush();
                    output.SelectionColor = TextMuted;
                    output.AppendText("> " + line + "\n");
                    output.ScrollToCaret();
                }
                catch { }
            }
            else
            {
                statusLabel.Text = "No program is currently running.";
            }
        }

        private void StopRunningProcess()
        {
            try
            {
                if (runningProc != null && !runningProc.HasExited)
                {
                    runningProc.Kill();
                    output.SelectionColor = TextError;
                    output.AppendText("[stopped]\n");
                }
            }
            catch { }
            runningProc = null;
            stopLink.Visible = false;
        }

        private void FormatCurrent()
        {
            var tab = ActiveTab;
            if (tab == null) return;
            string file = EnsureTempOrSavedFile(tab);
            try
            {
                var psi = new ProcessStartInfo(revoExe, "format \"" + file + "\"")
                {
                    UseShellExecute = false,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true,
                    CreateNoWindow = true,
                    StandardOutputEncoding = Encoding.UTF8
                };
                using (var p = Process.Start(psi))
                {
                    string formatted = p.StandardOutput.ReadToEnd();
                    string err = p.StandardError.ReadToEnd();
                    p.WaitForExit();
                    if (p.ExitCode == 0 && !string.IsNullOrEmpty(formatted))
                    {
                        tab.Editor.Text = formatted;
                        ApplySyntaxHighlighting(tab);
                        statusLabel.Text = "Formatted cleanly.";
                    }
                    else
                    {
                        output.SelectionColor = TextError;
                        output.Text = err;
                        statusLabel.Text = "Format failed.";
                    }
                }
            }
            catch (Exception ex)
            {
                output.SelectionColor = TextError;
                output.Text = "Error: " + ex.Message;
            }
        }

        private void BuildNative()
        {
            var tab = ActiveTab;
            if (tab == null) return;
            string file = EnsureTempOrSavedFile(tab);
            using (var dlg = new SaveFileDialog())
            {
                dlg.Filter = "Windows Executable (*.exe)|*.exe";
                dlg.FileName = Path.GetFileNameWithoutExtension(tab.FilePath ?? "program") + ".exe";
                if (dlg.ShowDialog() == DialogResult.OK)
                {
                    ExecRevoAsync("build \"" + file + "\" --release -o \"" + dlg.FileName + "\"", "Building native executable...");
                }
            }
        }

        private void LaunchRepl()
        {
            try { Process.Start(new ProcessStartInfo(revoExe) { UseShellExecute = true }); }
            catch (Exception ex) { MessageBox.Show("Could not launch REPL: " + ex.Message); }
        }

        private void OpenDoc(string docName)
        {
            string path = Path.Combine(installRoot, "docs", docName);
            if (!File.Exists(path)) path = Path.Combine(Directory.GetCurrentDirectory(), "docs", docName);
            if (File.Exists(path)) Process.Start(new ProcessStartInfo(path) { UseShellExecute = true });
            else MessageBox.Show("Documentation file not found: " + docName);
        }

        private void OpenFile()
        {
            using (var dlg = new OpenFileDialog())
            {
                dlg.Filter = "REVOLANG File (*.revo)|*.revo|All Files (*.*)|*.*";
                if (dlg.ShowDialog() == DialogResult.OK)
                {
                    OpenTab(dlg.FileName, File.ReadAllText(dlg.FileName, Encoding.UTF8));
                }
            }
        }

        private void SaveFile(EditorTab tab)
        {
            if (tab == null) return;
            if (string.IsNullOrEmpty(tab.FilePath)) { SaveFileAs(tab); return; }
            File.WriteAllText(tab.FilePath, tab.Editor.Text, Utf8NoBom);
            tab.IsDirty = false;
            UpdateTabTitle(tab);
            UpdateTitle();
            statusLabel.Text = "Saved " + Path.GetFileName(tab.FilePath);
        }

        private void SaveFileAs(EditorTab tab)
        {
            if (tab == null) return;
            using (var dlg = new SaveFileDialog())
            {
                dlg.Filter = "REVOLANG File (*.revo)|*.revo|All Files (*.*)|*.*";
                dlg.DefaultExt = "revo";
                if (dlg.ShowDialog() == DialogResult.OK)
                {
                    tab.FilePath = dlg.FileName;
                    SaveFile(tab);
                }
            }
        }

        private bool ConfirmDiscardTab(EditorTab tab)
        {
            if (!tab.IsDirty) return true;
            var res = MessageBox.Show(
                "Save changes to " + (string.IsNullOrEmpty(tab.FilePath) ? "Untitled.revo" : Path.GetFileName(tab.FilePath)) + "?",
                "REVOLANG IDLE",
                MessageBoxButtons.YesNoCancel,
                MessageBoxIcon.Question);
            if (res == DialogResult.Yes) { SaveFile(tab); return true; }
            return res == DialogResult.No;
        }

        private void MainForm_FormClosing(object sender, FormClosingEventArgs e)
        {
            StopRunningProcess();
            foreach (var tab in openTabs.ToArray())
            {
                if (!ConfirmDiscardTab(tab))
                {
                    e.Cancel = true;
                    return;
                }
            }
        }

        private void UpdateTabTitle(EditorTab tab)
        {
            string name = string.IsNullOrEmpty(tab.FilePath) ? "Untitled.revo" : Path.GetFileName(tab.FilePath);
            tab.Page.Text = name + (tab.IsDirty ? " *" : "");
            tabs.Invalidate();
        }

        private void UpdateTitle()
        {
            var tab = ActiveTab;
            if (tab == null) { Text = "REVOLANG IDLE"; return; }
            string name = string.IsNullOrEmpty(tab.FilePath) ? "Untitled.revo" : Path.GetFileName(tab.FilePath);
            Text = "REVOLANG IDLE — " + name + (tab.IsDirty ? " *" : "");
        }

        [STAThread]
        static void Main(string[] args)
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            string initFile = args.Length > 0 ? args[0] : null;
            Application.Run(new MainForm(initFile));
        }
    }

    internal class AboutDialog : Form
    {
        public AboutDialog()
        {
            Text = "About REVOLANG";
            Width = 640;
            Height = 620;
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MaximizeBox = false;
            MinimizeBox = false;
            StartPosition = FormStartPosition.CenterParent;
            BackColor = Color.FromArgb(10, 10, 12);
            ForeColor = Color.FromArgb(236, 232, 222);

            try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch { }

            var goldLine = new Panel { Dock = DockStyle.Top, Height = 2, BackColor = Color.FromArgb(212, 175, 55) };
            var header = new Panel { Dock = DockStyle.Top, Height = 86, BackColor = Color.FromArgb(16, 15, 13) };
            var logoBox = new PictureBox { Left = 18, Top = 16, Width = 54, Height = 54, SizeMode = PictureBoxSizeMode.Zoom };
            try
            {
                string logoPath = Path.Combine(Directory.GetParent(AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\', '/')).FullName, "assets", "revo-logo.png");
                if (File.Exists(logoPath)) logoBox.Image = Image.FromFile(logoPath);
            }
            catch { }

            var title = new Label
            {
                Text = "REVOLANG  v0.1.0",
                Left = 86,
                Top = 14,
                AutoSize = true,
                Font = new Font("Segoe UI", 16f, FontStyle.Bold),
                ForeColor = Color.FromArgb(245, 206, 98)
            };
            var tagline = new Label
            {
                Text = "Code in English. Think in Logic.",
                Left = 88,
                Top = 44,
                AutoSize = true,
                Font = new Font("Segoe UI", 9.5f),
                ForeColor = Color.FromArgb(200, 194, 180)
            };
            var authorLink = new LinkLabel
            {
                Text = "Author: techabbayi  (github.com/techabbayi)",
                Left = 88,
                Top = 62,
                AutoSize = true,
                Font = new Font("Segoe UI", 8.75f),
                LinkColor = Color.FromArgb(212, 175, 55),
                ActiveLinkColor = Color.FromArgb(250, 224, 138),
                VisitedLinkColor = Color.FromArgb(212, 175, 55)
            };
            authorLink.LinkClicked += (s, e) =>
            {
                try { Process.Start(new ProcessStartInfo("https://github.com/techabbayi") { UseShellExecute = true }); }
                catch { }
            };
            header.Controls.AddRange(new Control[] { logoBox, title, tagline, authorLink });

            var body = new RichTextBox
            {
                Dock = DockStyle.Fill,
                ReadOnly = true,
                BorderStyle = BorderStyle.None,
                BackColor = Color.FromArgb(14, 14, 18),
                ForeColor = Color.FromArgb(230, 226, 214),
                Font = new Font("Consolas", 9.5f),
                DetectUrls = false
            };
            var bodyPad = new Panel { Dock = DockStyle.Fill, BackColor = Color.FromArgb(14, 14, 18), Padding = new Padding(18, 12, 18, 10) };
            bodyPad.Controls.Add(body);

            AppendHeading(body, "WHY REVOLANG?\n");
            AppendBody(body,
                "• Independent language built in Rust (26 crates) — NOT a Python wrapper\n" +
                "  or translator. Zero AI runtime dependency.\n" +
                "• Structured English keywords + Java-style { } blocks. Whitespace &\n" +
                "  indentation NEVER change how a program runs.\n" +
                "• One shared frontend powers 3 execution engines:\n" +
                "  AST Interpreter  |  Bytecode VM  |  Native Compiler (Cranelift + LLVM).\n" +
                "• Static type safety (no silent coercions) + deny-by-default security\n" +
                "  capabilities (fs.read, fs.write, env.read, step/heap/timeout limits).\n\n");

            AppendHeading(body, "MEASURED BENCHMARKS  (benchmarks/bench.revo)\n");
            AppendBody(body,
                "Hardware: Intel Core i7-13620H  |  Windows 11  |  warmup=1, runs=5\n" +
                "  Native Executable (Cranelift):   92.2 ms median  (min 46.4, max 200.2)\n" +
                "  AST Interpreter:                737.9 ms median  (min 696.9, max 997.9)\n" +
                "  Bytecode VM:                    843.2 ms median  (min 799.4, max 1045.4)\n" +
                "  Native compile (1x):           2815.8 ms\n" +
                "  -> Native binary is ~8x faster than AST Interpreter on this workload.\n" +
                "  -> Optional LLVM 23.1.7 (clang -O3) backend included.\n\n");

            AppendHeading(body, "HOW REVOLANG COMPARES\n");
            AppendBody(body,
                "  Feature            Python      Java       Rust/C++    REVOLANG\n" +
                "  ────────────────────────────────────────────────────────────────\n" +
                "  English syntax     Partial     No         No          Yes\n" +
                "  Block style        Indent :    { }        { }         { } (free)\n" +
                "  Native .exe build  External    JVM/AOT    Yes         Built-in\n" +
                "  Bytecode VM        Yes         JVM        No          Built-in\n" +
                "  Capability sandbox Manual      Manual     Manual      Built-in\n" +
                "  Built-in AI/MCP    No          No         No          Yes\n\n");

            AppendHeading(body, "KEYBOARD SHORTCUTS\n");
            AppendBody(body,
                "  F5  Run (Interpreter)    F6  Run (Bytecode VM)    F7  Check Types\n" +
                "  F8  Lint Code            F9  Build Native .exe    Ctrl+Shift+F  Format\n" +
                "  Ctrl+T  New Tab          Ctrl+W  Close Tab        Ctrl+Space  Autocomplete\n");

            body.SelectionStart = 0;
            body.ScrollToCaret();

            var footer = new Panel { Dock = DockStyle.Bottom, Height = 50, BackColor = Color.FromArgb(10, 10, 12) };
            var footerLine = new Panel { Dock = DockStyle.Top, Height = 1, BackColor = Color.FromArgb(50, 44, 28) };
            var closeBtn = new Button
            {
                Text = "Close",
                Width = 96,
                Height = 30,
                Left = Width - 130,
                Top = 10,
                FlatStyle = FlatStyle.Flat,
                BackColor = Color.FromArgb(40, 35, 22),
                ForeColor = Color.FromArgb(245, 206, 98),
                Font = new Font("Segoe UI", 9f, FontStyle.Bold),
                Cursor = Cursors.Hand
            };
            closeBtn.FlatAppearance.BorderColor = Color.FromArgb(212, 175, 55);
            closeBtn.Click += (s, e) => Close();
            footer.Controls.Add(closeBtn);
            footer.Controls.Add(footerLine);

            Controls.Add(bodyPad);
            Controls.Add(footer);
            Controls.Add(header);
            Controls.Add(goldLine);
            AcceptButton = closeBtn;
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            MainForm.ApplyDarkTitleBar(Handle);
        }

        private static void AppendHeading(RichTextBox rtb, string text)
        {
            rtb.SelectionStart = rtb.TextLength;
            rtb.SelectionColor = Color.FromArgb(245, 206, 98);
            rtb.SelectionFont = new Font("Segoe UI", 9.5f, FontStyle.Bold);
            rtb.AppendText(text);
        }

        private static void AppendBody(RichTextBox rtb, string text)
        {
            rtb.SelectionStart = rtb.TextLength;
            rtb.SelectionColor = Color.FromArgb(228, 224, 212);
            rtb.SelectionFont = new Font("Consolas", 9.25f, FontStyle.Regular);
            rtb.AppendText(text);
        }
    }

    internal class ObsidianMenuRenderer : ToolStripProfessionalRenderer
    {
        private static readonly Color BgDark = Color.FromArgb(14, 14, 18);
        private static readonly Color BgHover = Color.FromArgb(46, 39, 22);
        private static readonly Color GoldBorder = Color.FromArgb(166, 136, 52);
        private static readonly Color TextLight = Color.FromArgb(240, 236, 226);
        private static readonly Color TextGold = Color.FromArgb(245, 206, 98);
        private static readonly Color TextDisabled = Color.FromArgb(115, 110, 98);

        public ObsidianMenuRenderer() : base(new ObsidianColorTable()) { }

        protected override void OnRenderItemText(ToolStripItemTextRenderEventArgs e)
        {
            if (!e.Item.Enabled) e.TextColor = TextDisabled;
            else if (e.Item.Selected || e.Item.Pressed || e.Item.Text.Contains("Run (F5)")) e.TextColor = TextGold;
            else e.TextColor = TextLight;
            base.OnRenderItemText(e);
        }

        protected override void OnRenderMenuItemBackground(ToolStripItemRenderEventArgs e)
        {
            var rect = new Rectangle(Point.Empty, e.Item.Size);
            if (e.Item.Selected || e.Item.Pressed)
            {
                using (var brush = new SolidBrush(BgHover)) e.Graphics.FillRectangle(brush, rect);
                using (var pen = new Pen(GoldBorder)) e.Graphics.DrawRectangle(pen, 0, 0, rect.Width - 1, rect.Height - 1);
            }
            else
            {
                Color bg = e.ToolStrip is MenuStrip ? Color.FromArgb(10, 10, 12) : BgDark;
                using (var brush = new SolidBrush(bg)) e.Graphics.FillRectangle(brush, rect);
            }
        }
    }

    internal class ObsidianColorTable : ProfessionalColorTable
    {
        private static readonly Color Bg = Color.FromArgb(14, 14, 18);
        private static readonly Color Hover = Color.FromArgb(40, 35, 22);
        private static readonly Color Border = Color.FromArgb(110, 90, 38);

        public override Color MenuItemSelected { get { return Hover; } }
        public override Color MenuItemSelectedGradientBegin { get { return Hover; } }
        public override Color MenuItemSelectedGradientEnd { get { return Hover; } }
        public override Color MenuItemPressedGradientBegin { get { return Color.FromArgb(26, 23, 16); } }
        public override Color MenuItemPressedGradientEnd { get { return Color.FromArgb(26, 23, 16); } }
        public override Color MenuItemBorder { get { return Border; } }
        public override Color ToolStripDropDownBackground { get { return Bg; } }
        public override Color MenuBorder { get { return Border; } }
        public override Color ImageMarginGradientBegin { get { return Bg; } }
        public override Color ImageMarginGradientMiddle { get { return Bg; } }
        public override Color ImageMarginGradientEnd { get { return Bg; } }
        public override Color SeparatorDark { get { return Color.FromArgb(56, 48, 28); } }
        public override Color SeparatorLight { get { return Color.FromArgb(56, 48, 28); } }
        public override Color ToolStripBorder { get { return Color.FromArgb(10, 10, 12); } }
        public override Color StatusStripGradientBegin { get { return Color.FromArgb(10, 10, 12); } }
        public override Color StatusStripGradientEnd { get { return Color.FromArgb(10, 10, 12); } }
    }
}
