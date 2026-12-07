import flash.display.Bitmap;
import flash.display.BitmapData;
import flash.display.Shape;
import flash.display.Sprite;
import flash.geom.ColorTransform;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFieldAutoSize;
import flash.text.TextFormat;

@:font("DejaVuSans-Bold.ttf", " -~")
class NameFont extends Font {}

// A85: the tester's icon pack "ReVIved / Online play" (original art, 64 px PNGs). The `tint` art is
// white with a dark outline and is multiplied by the player's colour; the `color` art is used as is.
@:bitmap("icons/tint-marker-visible.png") class IconOverhead extends BitmapData {}
@:bitmap("icons/tint-marker-edge.png") class IconEdge extends BitmapData {}
@:bitmap("icons/color-player-peer.png") class IconPlayers extends BitmapData {}
@:bitmap("icons/color-player-downed.png") class IconDowned extends BitmapData {}
@:bitmap("icons/color-session-network.png") class IconNetwork extends BitmapData {}
@:bitmap("icons/color-session-join.png") class IconJoin extends BitmapData {}
@:bitmap("icons/color-session-leave.png") class IconLeave extends BitmapData {}

/// Shared look: dark glass panels with a coloured edge, like the reference HUD.
class Look {
    public static inline var PANEL = 0x0E1218;
    public static inline var PANEL_ALPHA = 0.74;
    public static inline var TEXT = 0xFFFFFF;
    public static inline var MUTED = 0xAEB8C2;
    public static inline var ACCENT = 0x74EDCC;

    /// A 64 px icon drawn `size` px wide, centred on (0, 0), optionally multiplied by `tint`.
    public static function icon(data:BitmapData, size:Float, tint:Int = -1):Sprite {
        var holder = new Sprite();
        var b = new Bitmap(data);
        b.smoothing = true;
        b.width = size;
        b.height = size;
        b.x = -size / 2;
        b.y = -size / 2;
        if (tint >= 0) {
            b.transform.colorTransform = new ColorTransform(((tint >> 16) & 255) / 255, ((tint >> 8) & 255) / 255,
                (tint & 255) / 255, 1);
        }
        holder.addChild(b);
        return holder;
    }

    public static function field(font:String, size:Int, colour:Int):TextField {
        var f = new TextField();
        f.embedFonts = true;
        f.selectable = false;
        f.autoSize = TextFieldAutoSize.LEFT;
        f.defaultTextFormat = new TextFormat(font, size, colour);
        return f;
    }

    public static function panel(g:flash.display.Graphics, x:Float, y:Float, w:Float, h:Float, edge:Int, edgeAlpha:Float) {
        g.lineStyle(1.5, edge, edgeAlpha);
        g.beginFill(PANEL, PANEL_ALPHA);
        g.drawRoundRect(x, y, w, h, 12);
        g.endFill();
        g.lineStyle();
    }
}

/// One remote player's marker: an icon + name/distance pill with a pointer down to the head
/// (mode 1), or the same pill pinned to the screen edge with an off-screen arrow (mode 2).
class Mark extends Sprite {
    public var nameField:TextField;
    public var distField:TextField;
    public var pill:Shape;
    public var badge:Sprite;
    public var arrow:Sprite;
    public var mode:Int = 0;
    public var cx:Float = 0;
    public var cy:Float = 0;
    public var shownName:String = null;
    public var depth:Float = 0;
    var tint:Int = -1;
    var font:String;

    public function new(font:String) {
        super();
        this.font = font;
        pill = new Shape();
        addChild(pill);
        nameField = Look.field(font, 22, Look.TEXT);
        distField = Look.field(font, 16, Look.MUTED);
        addChild(nameField);
        addChild(distField);
    }

    /// Lays the marker out around (0, 0) = the pointer tip (mode 1) or the pill centre (mode 2).
    public function relayout(name:String, dist:String, newMode:Int, angle:Float, newTint:Int) {
        if (newTint != tint) {
            // The icons carry the player's colour: rebuild them when it changes.
            if (badge != null) removeChild(badge);
            if (arrow != null) removeChild(arrow);
            badge = Look.icon(new IconOverhead(0, 0), 28, newTint);
            arrow = Look.icon(new IconEdge(0, 0), 30, newTint);
            addChild(badge);
            addChild(arrow);
            nameField.textColor = newTint;
            tint = newTint;
        }
        nameField.text = name;
        distField.text = dist;
        distField.visible = dist != "";
        var iconW = 28.0;
        var gap = 8.0;
        var textW = Math.max(nameField.width, distField.visible ? distField.width : 0);
        var w = 10 + iconW + gap + textW + 12;
        var h = Math.max(iconW + 10, nameField.height + (distField.visible ? distField.height - 8 : 0) + 6);
        var top = newMode == 1 ? -h - 10 : -h / 2;
        var left = -w / 2;
        badge.x = left + 10 + iconW / 2;
        badge.y = top + h / 2;
        nameField.x = left + 10 + iconW + gap;
        nameField.y = top + (distField.visible ? 1 : (h - nameField.height) / 2);
        distField.x = nameField.x;
        distField.y = nameField.y + nameField.height - 8;
        var g = pill.graphics;
        g.clear();
        Look.panel(g, left, top, w, h, tint, 0.85);
        // A thin coloured bar on the left edge, as in the icon pack's guide.
        g.beginFill(tint, 0.95);
        g.drawRect(left + 1, top + 4, 3, h - 8);
        g.endFill();
        if (newMode == 1) {
            // Pointer from the pill down to the head.
            g.beginFill(tint, 0.95);
            g.moveTo(-7, -10);
            g.lineTo(7, -10);
            g.lineTo(0, -1);
            g.lineTo(-7, -10);
            g.endFill();
        }
        arrow.visible = newMode == 2;
        if (newMode == 2) {
            // marker-edge points right before rotation; it sits just outside the pill.
            var r = angle * Math.PI / 180;
            var reach = Math.max(w, h) / 2 + 12;
            arrow.x = Math.cos(r) * reach;
            arrow.y = Math.sin(r) * reach;
            arrow.rotation = angle;
        }
        mode = newMode;
        shownName = key(name, dist, newMode, angle, newTint);
    }

    public static function key(name:String, dist:String, mode:Int, angle:Float, tint:Int):String {
        return name + "\n" + dist + "\n" + mode + "\n" + Math.round(angle / 10) + "\n" + tint;
    }
}

/// The session bar at the top of the screen: title and player count, who is in, and ping.
class SessionBar extends Sprite {
    var bg:Shape;
    var title:TextField;
    var count:TextField;
    var playersLabel:TextField;
    var players:TextField;
    var ping:TextField;
    var iconPlayers:Sprite;
    var iconPing:Sprite;
    var dividers:Shape;

    public function new(font:String) {
        super();
        bg = new Shape();
        addChild(bg);
        dividers = new Shape();
        addChild(dividers);
        title = Look.field(font, 18, Look.TEXT);
        count = Look.field(font, 18, Look.ACCENT);
        playersLabel = Look.field(font, 18, Look.MUTED);
        players = Look.field(font, 18, Look.TEXT);
        ping = Look.field(font, 18, Look.ACCENT);
        playersLabel.text = "Players";
        iconPlayers = Look.icon(new IconPlayers(0, 0), 24);
        iconPing = Look.icon(new IconNetwork(0, 0), 22);
        for (c in [title, count, playersLabel, players, ping]) addChild(c);
        addChild(iconPlayers);
        addChild(iconPing);
    }

    /// Lays out the segments left to right, centred on x = 0, top at y = 0.
    public function set(t:String, c:String, p:String, ms:String) {
        title.text = t;
        count.text = c;
        players.text = p;
        ping.text = ms;
        var h = 34.0;
        var pad = 14.0;
        var x = pad + 10;
        var mid = h / 2;
        var cuts = [];
        title.x = x;
        x += title.width + 6;
        count.x = x;
        x += count.width + pad;
        cuts.push(x);
        x += pad;
        iconPlayers.x = x + 12;
        x += 24 + 6;
        playersLabel.x = x;
        x += playersLabel.width + 6;
        players.x = x;
        x += players.width + pad;
        iconPing.visible = ping.visible = ms != "";
        if (ms != "") {
            cuts.push(x);
            x += pad;
            iconPing.x = x + 11;
            x += 22 + 6;
            ping.x = x;
            x += ping.width + pad;
        }
        var w = x;
        for (f in [title, count, playersLabel, players, ping]) f.y = mid - f.height / 2;
        iconPlayers.y = iconPing.y = mid;
        // Centre the whole bar on x = 0.
        var shift = -w / 2;
        for (o in [title, count, playersLabel, players, ping]) o.x += shift;
        iconPlayers.x += shift;
        iconPing.x += shift;
        var g = bg.graphics;
        g.clear();
        Look.panel(g, shift, 0, w, h, 0x2A3340, 0.9);
        // The pack's three-stripe mark at the left end.
        var stripes = [0x74EDCC, 0xFF8FB8, 0xFFD36E];
        for (i in 0...3) {
            g.beginFill(stripes[i], 1);
            g.moveTo(shift + 6 + i * 5, h - 9);
            g.lineTo(shift + 9 + i * 5, 9);
            g.lineTo(shift + 12 + i * 5, 9);
            g.lineTo(shift + 9 + i * 5, h - 9);
            g.endFill();
        }
        title.x += 8;
        count.x += 8;
        var d = dividers.graphics;
        d.clear();
        d.lineStyle(1, 0x3A4552, 1);
        for (cx in cuts) {
            d.moveTo(shift + cx + 8, 8);
            d.lineTo(shift + cx + 8, h - 8);
        }
    }
}

class Main {
    static var marks = new Map<Int, Mark>();
    static var font:String;
    static var alert:Sprite;
    static var alertText:TextField;
    static var alertBg:Shape;
    static var alertIcon:Sprite;
    static var menu:TextField;
    static var bar:SessionBar;

    static function main() {
        Font.registerFont(NameFont);
        font = new NameFont().fontName;
        var root:Dynamic = flash.Lib.current;
        root.playerTag = update;
        root.joinAlert = showAlert;
        root.debugMenu = showMenu;
        root.sessionBar = showBar;
        menu = new TextField();
        menu.embedFonts = true;
        menu.selectable = false;
        menu.multiline = true;
        menu.autoSize = TextFieldAutoSize.LEFT;
        menu.defaultTextFormat = new TextFormat(font, 43, 0xFFFFFF);
        menu.background = true;
        menu.backgroundColor = 0x102030;
        menu.visible = false;
        menu.x = 52;
        menu.y = 315;
        flash.Lib.current.addChild(menu);
        alert = new Sprite();
        alertBg = new Shape();
        alert.addChild(alertBg);
        alertText = Look.field(font, 24, Look.TEXT);
        alert.addChild(alertText);
        alert.visible = false;
        flash.Lib.current.addChild(alert);
        bar = new SessionBar(font);
        bar.visible = false;
        flash.Lib.current.addChild(bar);
    }

    /// 1 at 1080p, 2 at 2160p: the bar and alerts are laid out in 1080p units.
    static function uiScale():Float {
        return flash.Lib.current.stage.stageWidth >= 3000 ? 2.0 : 1.0;
    }

    static function showMenu(text:String):Bool {
        menu.text = text;
        menu.visible = text != "";
        flash.Lib.current.setChildIndex(menu, flash.Lib.current.numChildren - 1);
        return true;
    }

    /// A join/leave notice in a panel with the pack's joined/left icon.
    static function showAlert(text:String):Bool {
        alert.visible = text != "";
        if (text == "") return true;
        var lower = text.toLowerCase();
        var leaving = lower.indexOf("left") >= 0 || lower.indexOf("disconnected") >= 0 || lower.indexOf("lost") >= 0;
        if (alertIcon != null) alert.removeChild(alertIcon);
        alertIcon = Look.icon(leaving ? new IconLeave(0, 0) : new IconJoin(0, 0), 28);
        alert.addChild(alertIcon);
        alertText.text = text;
        var h = 42.0;
        alertIcon.x = 12 + 14;
        alertIcon.y = h / 2;
        alertText.x = 12 + 28 + 10;
        alertText.y = (h - alertText.height) / 2;
        var w = alertText.x + alertText.width + 14;
        var g = alertBg.graphics;
        g.clear();
        Look.panel(g, 0, 0, w, h, leaving ? 0xFF8FB8 : Look.ACCENT, 0.9);
        var s = uiScale();
        alert.scaleX = alert.scaleY = s;
        alert.x = 52 * s;
        alert.y = 210 * s;
        flash.Lib.current.setChildIndex(alert, flash.Lib.current.numChildren - 1);
        return true;
    }

    /// The top session bar. An empty title hides it.
    static function showBar(title:String, count:String, players:String, ping:String):Bool {
        bar.visible = title != "";
        if (title == "") return true;
        bar.set(title, count, players, ping);
        var s = uiScale();
        bar.scaleX = bar.scaleY = s;
        bar.x = flash.Lib.current.stage.stageWidth / 2;
        bar.y = 10 * s;
        return true;
    }

    /// mode 0 = remove; 1 = tag with its pointer tip at (x, y); 2 = edge marker centred at (x, y),
    /// its arrow at `angle` degrees (0 = right, 90 = down). `scale` shrinks far players, `alpha`
    /// fades them; `depth` (larger = nearer) orders overlapping tags; `tint` (0xRRGGBB) is the
    /// player's colour.
    static function update(id:Int, name:String, dist:String, x:Float, y:Float, mode:Int, angle:Float,
            scale:Float, alpha:Float, depth:Float, tint:Int):Bool {
        var m = marks.get(id);
        if (mode == 0) {
            if (m != null) {
                m.parent.removeChild(m);
                marks.remove(id);
            }
            return true;
        }
        var fresh = m == null;
        if (fresh) {
            m = new Mark(font);
            flash.Lib.current.addChild(m);
            marks.set(id, m);
        }
        var modeChanged = m.mode != mode;
        var key = Mark.key(name, dist, mode, angle, tint);
        if (m.shownName != key) m.relayout(name, dist, mode, angle, tint);
        var base = flash.Lib.current.stage.stageWidth >= 3000 ? 1.6 : 1.2;
        var s = base * scale;
        // Light smoothing against frame-to-frame wobble; jumps (mode change, teleport) snap.
        var jump = Math.abs(x - m.cx) + Math.abs(y - m.cy) > 260 * base;
        if (fresh || modeChanged || jump) {
            m.cx = x;
            m.cy = y;
        } else {
            m.cx += (x - m.cx) * 0.6;
            m.cy += (y - m.cy) * 0.6;
        }
        m.scaleX = m.scaleY = s;
        m.alpha = alpha;
        m.x = m.cx;
        m.y = m.cy;
        m.depth = depth;
        // Nearer players on top; the bar, menu and alert stay above all tags.
        var root = flash.Lib.current;
        var idx = 0;
        for (other in marks) {
            if (other != m && other.depth < depth) idx++;
        }
        root.setChildIndex(m, Std.int(Math.min(idx + 3, root.numChildren - 1)));
        if (bar.visible) root.setChildIndex(bar, root.numChildren - 1);
        if (alert.visible) root.setChildIndex(alert, root.numChildren - 1);
        if (menu.visible) root.setChildIndex(menu, root.numChildren - 1);
        return true;
    }
}
