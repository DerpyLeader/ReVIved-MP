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
@:bitmap("icons/tint-player-host.png") class IconHost extends BitmapData {}
@:bitmap("icons/color-player-downed.png") class IconDowned extends BitmapData {}
@:bitmap("icons/color-session-network.png") class IconNetwork extends BitmapData {}
@:bitmap("icons/color-session-join.png") class IconJoin extends BitmapData {}
@:bitmap("icons/color-session-leave.png") class IconLeave extends BitmapData {}

/// Shared look (A85, slim pass): small, low-contrast glass chips that stay out of the way.
class Look {
    public static inline var PANEL = 0x0B0F14;
    public static inline var PANEL_ALPHA = 0.5;
    public static inline var TEXT = 0xFFFFFF;
    public static inline var MUTED = 0xB4BEC8;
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

    /// A soft chip: no border, rounded ends.
    public static function chip(g:flash.display.Graphics, x:Float, y:Float, w:Float, h:Float) {
        g.beginFill(PANEL, PANEL_ALPHA);
        g.drawRoundRect(x, y, w, h, h);
        g.endFill();
    }
}

/// One remote player's marker: a slim chip "icon name · 15 m" with a small pointer down to the
/// head (mode 1), or the same chip pinned to the screen edge with an off-screen arrow (mode 2).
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

    public function new(font:String) {
        super();
        pill = new Shape();
        addChild(pill);
        nameField = Look.field(font, 15, Look.TEXT);
        distField = Look.field(font, 12, Look.MUTED);
        addChild(nameField);
        addChild(distField);
    }

    /// Lays the marker out around (0, 0) = the pointer tip (mode 1) or the chip centre (mode 2).
    public function relayout(name:String, dist:String, newMode:Int, angle:Float, newTint:Int) {
        if (newTint != tint) {
            // The icons carry the player's colour: rebuild them when it changes.
            if (badge != null) removeChild(badge);
            if (arrow != null) removeChild(arrow);
            badge = Look.icon(new IconOverhead(0, 0), 16, newTint);
            arrow = Look.icon(new IconEdge(0, 0), 18, newTint);
            addChild(badge);
            addChild(arrow);
            tint = newTint;
        }
        nameField.text = name;
        distField.text = dist;
        distField.visible = dist != "";
        var h = 22.0;
        var iconW = 16.0;
        var w = 7 + iconW + 5 + nameField.width + (distField.visible ? 5 + distField.width : 0) + 9;
        var top = newMode == 1 ? -h - 6 : -h / 2;
        var left = -w / 2;
        badge.x = left + 7 + iconW / 2;
        badge.y = top + h / 2;
        nameField.x = left + 7 + iconW + 5;
        nameField.y = top + (h - nameField.height) / 2;
        distField.x = nameField.x + nameField.width + 5;
        distField.y = top + (h - distField.height) / 2 + 1;
        var g = pill.graphics;
        g.clear();
        Look.chip(g, left, top, w, h);
        if (newMode == 1) {
            // A small pointer in the player's colour, down to the head.
            g.beginFill(tint, 0.9);
            g.moveTo(-4, -6);
            g.lineTo(4, -6);
            g.lineTo(0, -1);
            g.lineTo(-4, -6);
            g.endFill();
        }
        arrow.visible = newMode == 2;
        if (newMode == 2) {
            // marker-edge points right before rotation; it sits just outside the chip.
            var r = angle * Math.PI / 180;
            var reach = Math.max(w, h) / 2 + 8;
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

/// The small top bar: host, players and ping, each an icon and a short text.
class SessionBar extends Sprite {
    var bg:Shape;
    var host:TextField;
    var count:TextField;
    var ping:TextField;
    var iconHost:Sprite;
    var iconPlayers:Sprite;
    var iconPing:Sprite;
    var area:TextField;
    var iconArea:Sprite;
    var dots:Shape;

    public function new(font:String) {
        super();
        bg = new Shape();
        addChild(bg);
        dots = new Shape();
        addChild(dots);
        host = Look.field(font, 13, Look.TEXT);
        count = Look.field(font, 13, Look.TEXT);
        ping = Look.field(font, 13, Look.TEXT);
        iconHost = Look.icon(new IconHost(0, 0), 14, 0xFFD36E);
        iconPlayers = Look.icon(new IconPlayers(0, 0), 14);
        iconPing = Look.icon(new IconNetwork(0, 0), 13);
        area = Look.field(font, 13, Look.TEXT);
        iconArea = new Sprite();
        for (c in [host, count, ping, area]) addChild(c);
        for (c in [iconHost, iconPlayers, iconPing, iconArea]) addChild(c);
    }

    /// Lays out "crown host · people n/16 · bars ms", centred on x = 0, top at y = 0. An empty
    /// part (unknown ping) is left out.
    /// The area part (A118): whose game supplies the traffic and pedestrians where this player is. `mine`:
    /// a filled green disc with a ring (this player hosts its area); otherwise a blue ring with a dot (it
    /// is in another player's area). Drawn here, the icon pack has no such icon.
    public function set(h:String, c:String, ms:String, a:String, mine:Bool) {
        host.text = h;
        count.text = c;
        ping.text = ms;
        area.text = a;
        var ag = iconArea.graphics;
        ag.clear();
        if (mine) {
            ag.lineStyle(1.5, 0x6EE7A0, 1);
            ag.drawCircle(0, 0, 6);
            ag.lineStyle();
            ag.beginFill(0x6EE7A0, 1);
            ag.drawCircle(0, 0, 3.5);
            ag.endFill();
        } else {
            ag.lineStyle(1.5, 0x7CC4FF, 1);
            ag.drawCircle(0, 0, 6);
            ag.lineStyle();
            ag.beginFill(0x7CC4FF, 1);
            ag.drawCircle(0, 0, 1.6);
            ag.endFill();
        }
        var height = 22.0;
        var parts:Array<{icon:Sprite, text:TextField}> = [];
        for (p in [{icon: iconHost, text: host}, {icon: iconPlayers, text: count}, {icon: iconPing, text: ping}, {icon: iconArea, text: area}]) {
            var on = p.text.text != "";
            p.icon.visible = p.text.visible = on;
            if (on) parts.push(p);
        }
        var x = 9.0;
        var seps = [];
        for (i in 0...parts.length) {
            if (i > 0) {
                seps.push(x + 5);
                x += 10;
            }
            parts[i].icon.x = x + 7;
            parts[i].icon.y = height / 2;
            x += 14 + 4;
            parts[i].text.x = x;
            parts[i].text.y = (height - parts[i].text.height) / 2;
            x += parts[i].text.width;
        }
        var w = x + 9;
        var shift = -w / 2;
        for (p in parts) {
            p.icon.x += shift;
            p.text.x += shift;
        }
        var g = bg.graphics;
        g.clear();
        Look.chip(g, shift, 0, w, height);
        var d = dots.graphics;
        d.clear();
        for (sx in seps) {
            d.beginFill(Look.MUTED, 0.7);
            d.drawCircle(shift + sx, height / 2, 1.5);
            d.endFill();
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
        alertText = Look.field(font, 13, Look.TEXT);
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

    /// A join/leave notice: a small chip with the pack's joined/left icon, under the top bar.
    static function showAlert(text:String):Bool {
        alert.visible = text != "";
        if (text == "") return true;
        var lower = text.toLowerCase();
        var leaving = lower.indexOf("left") >= 0 || lower.indexOf("disconnected") >= 0 || lower.indexOf("lost") >= 0;
        if (alertIcon != null) alert.removeChild(alertIcon);
        alertIcon = Look.icon(leaving ? new IconLeave(0, 0) : new IconJoin(0, 0), 14);
        alert.addChild(alertIcon);
        alertText.text = text;
        var h = 22.0;
        alertIcon.x = 9 + 7;
        alertIcon.y = h / 2;
        alertText.x = 9 + 14 + 5;
        alertText.y = (h - alertText.height) / 2;
        var w = alertText.x + alertText.width + 9;
        var g = alertBg.graphics;
        g.clear();
        Look.chip(g, 0, 0, w, h);
        var s = uiScale();
        alert.scaleX = alert.scaleY = s;
        alert.x = flash.Lib.current.stage.stageWidth / 2 - w * s / 2;
        alert.y = 38 * s;
        flash.Lib.current.setChildIndex(alert, flash.Lib.current.numChildren - 1);
        return true;
    }

    /// The top bar: host, players ("3/16") and ping ("32 ms"); an unknown part is "" and left out.
    /// An empty player count hides the bar.
    static function showBar(host:String, count:String, ping:String, area:String, mine:String):Bool {
        bar.visible = count != "";
        if (count == "") return true;
        bar.set(host, count, ping, area == null ? "" : area, mine == "1");
        var s = uiScale();
        bar.scaleX = bar.scaleY = s;
        bar.x = flash.Lib.current.stage.stageWidth / 2;
        bar.y = 8 * s;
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
        var base = flash.Lib.current.stage.stageWidth >= 3000 ? 1.8 : 1.3;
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
