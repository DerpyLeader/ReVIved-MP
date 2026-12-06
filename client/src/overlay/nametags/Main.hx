import flash.display.Sprite;
import flash.display.Shape;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFieldAutoSize;
import flash.text.TextFormat;

@:font("DejaVuSans-Bold.ttf", " -~")
class NameFont extends Font {}

/// One remote player's marker: a name/distance pill with a pointer down to the head (mode 1),
/// or the same pill pinned to the screen edge with an arrow pointing off screen (mode 2).
class Mark extends Sprite {
    public var nameField:TextField;
    public var distField:TextField;
    public var pill:Shape;
    public var arrow:Shape;
    public var mode:Int = 0;
    public var cx:Float = 0;
    public var cy:Float = 0;
    public var shownName:String = null;
    public var depth:Float = 0;

    public function new(font:String) {
        super();
        pill = new Shape();
        addChild(pill);
        nameField = field(font, 26, 0xFFFFFF);
        distField = field(font, 19, 0xB8E6DF);
        addChild(nameField);
        addChild(distField);
        arrow = new Shape();
        addChild(arrow);
    }

    static function field(font:String, size:Int, colour:Int):TextField {
        var f = new TextField();
        f.embedFonts = true;
        f.selectable = false;
        f.autoSize = TextFieldAutoSize.LEFT;
        f.defaultTextFormat = new TextFormat(font, size, colour);
        return f;
    }

    /// Lays the pill out around (0, 0) = the pointer tip (mode 1) or the pill centre (mode 2).
    public function relayout(name:String, dist:String, newMode:Int, angle:Float) {
        nameField.text = name;
        distField.text = dist;
        distField.visible = dist != "";
        var w = Math.max(nameField.width, distField.visible ? distField.width : 0) + 22;
        var h = nameField.height + (distField.visible ? distField.height - 6 : 0) + 6;
        var top = newMode == 1 ? -h - 12 : -h / 2;
        nameField.x = -nameField.width / 2;
        nameField.y = top + 2;
        distField.x = -distField.width / 2;
        distField.y = nameField.y + nameField.height - 6;
        var g = pill.graphics;
        g.clear();
        g.lineStyle(2, 0x42FFE0, 0.9);
        g.beginFill(0x0B1620, 0.78);
        g.drawRoundRect(-w / 2, top, w, h, 14);
        g.endFill();
        g.lineStyle();
        if (newMode == 1) {
            // Pointer from the pill down to the head.
            g.beginFill(0x42FFE0, 0.95);
            g.moveTo(-8, -12);
            g.lineTo(8, -12);
            g.lineTo(0, -1);
            g.lineTo(-8, -12);
            g.endFill();
        }
        var a = arrow.graphics;
        a.clear();
        arrow.visible = newMode == 2;
        if (newMode == 2) {
            // An arrow just outside the pill, pointing towards the player.
            a.beginFill(0x42FFE0, 0.95);
            a.moveTo(0, -11);
            a.lineTo(16, 0);
            a.lineTo(0, 11);
            a.lineTo(0, -11);
            a.endFill();
            var r = angle * Math.PI / 180;
            var reach = Math.max(w, h) / 2 + 6;
            arrow.x = Math.cos(r) * reach;
            arrow.y = Math.sin(r) * reach;
            arrow.rotation = angle;
        }
        mode = newMode;
        shownName = name + "\n" + dist + "\n" + newMode + "\n" + Math.round(angle / 10);
    }
}

class Main {
    static var marks = new Map<Int, Mark>();
    static var font:String;
    static var alert:TextField;
    static var menu:TextField;

    static function main() {
        Font.registerFont(NameFont);
        font = new NameFont().fontName;
        var root:Dynamic = flash.Lib.current;
        root.playerTag = update;
        root.joinAlert = showAlert;
        root.debugMenu = showMenu;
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
        alert = new TextField();
        alert.embedFonts = true;
        alert.selectable = false;
        alert.autoSize = TextFieldAutoSize.LEFT;
        alert.defaultTextFormat = new TextFormat(font, 42, 0xFFFFFF);
        alert.visible = false;
        flash.Lib.current.addChild(alert);
    }

    static function showMenu(text:String):Bool {
        menu.text = text;
        menu.visible = text != "";
        flash.Lib.current.setChildIndex(menu, flash.Lib.current.numChildren - 1);
        return true;
    }

    static function showAlert(text:String):Bool {
        alert.background = true;
        alert.backgroundColor = 0x102030;
        alert.x = 52;
        alert.y = 210;
        alert.text = text;
        alert.visible = text != "";
        flash.Lib.current.setChildIndex(alert, flash.Lib.current.numChildren - 1);
        return true;
    }

    /// mode 0 = remove; 1 = tag with its pointer tip at (x, y); 2 = edge marker centred at (x, y),
    /// its arrow at `angle` degrees (0 = right, 90 = down). `scale` shrinks far players, `alpha`
    /// fades them; `depth` (larger = nearer) orders overlapping tags.
    static function update(id:Int, name:String, dist:String, x:Float, y:Float, mode:Int, angle:Float,
            scale:Float, alpha:Float, depth:Float):Bool {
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
        var key = name + "\n" + dist + "\n" + mode + "\n" + Math.round(angle / 10);
        if (m.shownName != key) m.relayout(name, dist, mode, angle);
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
        // Nearer players on top; the menu and alert stay above all tags.
        var root = flash.Lib.current;
        var idx = 0;
        for (other in marks) {
            if (other != m && other.depth < depth) idx++;
        }
        root.setChildIndex(m, Std.int(Math.min(idx + 2, root.numChildren - 1)));
        if (alert.visible) root.setChildIndex(alert, root.numChildren - 1);
        if (menu.visible) root.setChildIndex(menu, root.numChildren - 1);
        return true;
    }
}
