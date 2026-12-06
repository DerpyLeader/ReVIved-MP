import flash.display.Sprite;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFieldAutoSize;
import flash.text.TextFormat;

@:font("DejaVuSans-Bold.ttf", " -~")
class NameFont extends Font {}

class Main {
    static var labels = new Map<Int, Sprite>();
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
    static function update(id:Int, name:String, x:Float, y:Float, show:Bool):Bool {
        var label = labels.get(id);
        if (!show) {
            if (label != null) {
                label.parent.removeChild(label);
                labels.remove(id);
            }
            return true;
        }
        if (label == null) {
            label = new Sprite();
            var field = new TextField();
            field.embedFonts = true;
            field.autoSize = TextFieldAutoSize.LEFT;
            field.defaultTextFormat = new TextFormat(font, 24, 0xFFFFFF);
            field.selectable = false;
            field.x = 8;
            label.addChild(field);
            flash.Lib.current.addChild(label);
            labels.set(id, label);
        }
        var field:TextField = cast label.getChildAt(0);
        if (field.text != name) {
            field.text = name;
            label.graphics.clear();
            label.graphics.beginFill(0x102030, 0.9);
            label.graphics.drawRoundRect(0, 0, field.width + 16, field.height + 4, 8);
            label.graphics.endFill();
            label.graphics.beginFill(0x42FFE0);
            label.graphics.drawRect(4, field.height + 1, field.width + 8, 3);
            label.graphics.endFill();
        }
        label.scaleX = label.scaleY = flash.Lib.current.stage.stageWidth >= 3000 ? 1.7 : 1.3;
        label.x = x - label.width / 2;
        label.y = y - label.height;
        return true;
    }
}
