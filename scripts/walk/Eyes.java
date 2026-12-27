import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.UiAutomation;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.HandlerThread;
import android.os.Looper;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityWindowInfo;
import java.io.BufferedReader;
import java.io.FileOutputStream;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Constructor;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Says what is on the screen, as TalkBack would hear it. It runs with the rights of adb's shell, like `uiautomator dump`, but it stays
 * there, so that a look takes a tenth of a second, it doesn't wait for a page that never comes to rest, and it sees every window.
 *
 * For each line that it reads, it answers one line of JSON.
 */
public final class Eyes {
    private static UiAutomation eyes;

    public static void main(String[] args) throws Exception {
        PrintStream out = new PrintStream(new FileOutputStream(java.io.FileDescriptor.out), false, "UTF-8");
        Looper.prepareMainLooper();
        HandlerThread thread = new HandlerThread("eyes");
        thread.start();
        Class<?> connection = Class.forName("android.app.UiAutomationConnection");
        Constructor<?> made = connection.getDeclaredConstructor();
        made.setAccessible(true);
        Constructor<?> opens = UiAutomation.class.getDeclaredConstructor(Looper.class, Class.forName("android.app.IUiAutomationConnection"));
        opens.setAccessible(true);
        eyes = (UiAutomation) opens.newInstance(thread.getLooper(), made.newInstance());
        java.lang.reflect.Method connect = UiAutomation.class.getDeclaredMethod("connect");
        connect.setAccessible(true);
        connect.invoke(eyes);
        out.println("{\"ready\":true}");
        out.flush();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in));
        while (in.readLine() != null) {
            String said;
            try {
                said = look().toString();
            } catch (Throwable e) {
                said = new JSONObject().put("error", String.valueOf(e)).toString();
            }
            out.println(said);
            out.flush();
        }
        System.exit(0);
    }

    private static JSONObject look() throws Exception {
        // Setting it anew also empties what is remembered of the last look.
        AccessibilityServiceInfo info = eyes.getServiceInfo();
        info.flags |= AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS | AccessibilityServiceInfo.FLAG_INCLUDE_NOT_IMPORTANT_VIEWS
            | AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS;
        eyes.setServiceInfo(info);
        JSONArray windows = new JSONArray();
        List<AccessibilityWindowInfo> all = eyes.getWindows();
        for (AccessibilityWindowInfo window : all) {
            Rect at = new Rect();
            window.getBoundsInScreen(at);
            JSONObject one = new JSONObject().put("type", window.getType()).put("layer", window.getLayer()).put("active", window.isActive())
                .put("focused", window.isFocused()).put("title", String.valueOf(window.getTitle())).put("at", bounds(at));
            AccessibilityNodeInfo root = window.getRoot();
            JSONArray nodes = new JSONArray();
            if (root != null) {
                one.put("package", String.valueOf(root.getPackageName()));
                add(nodes, root, -1);
            }
            windows.put(one.put("nodes", nodes));
        }
        return new JSONObject().put("windows", windows);
    }

    private static void add(JSONArray nodes, AccessibilityNodeInfo node, int parent) throws Exception {
        if (nodes.length() > 4000) return;
        int here = nodes.length();
        Rect at = new Rect();
        node.getBoundsInScreen(at);
        JSONObject one = new JSONObject().put("in", parent).put("at", bounds(at)).put("class", String.valueOf(node.getClassName()));
        put(one, "text", node.getText());
        put(one, "desc", node.getContentDescription());
        put(one, "hint", node.getHintText());
        put(one, "pane", node.getPaneTitle());
        Bundle extras = node.getExtras();
        if (extras != null) {
            put(one, "role", extras.getCharSequence("AccessibilityNodeInfo.roleDescription"));
            put(one, "state", extras.getCharSequence("androidx.view.accessibility.AccessibilityNodeInfoCompat.STATE_DESCRIPTION_KEY"));
        }
        if (android.os.Build.VERSION.SDK_INT >= 30) put(one, "state", node.getStateDescription());
        flag(one, "tap", node.isClickable());
        flag(one, "hold", node.isLongClickable());
        flag(one, "off", !node.isEnabled());
        flag(one, "edit", node.isEditable());
        flag(one, "check", node.isCheckable());
        flag(one, "checked", node.isChecked());
        flag(one, "selected", node.isSelected());
        flag(one, "focused", node.isFocused());
        flag(one, "scrolls", node.isScrollable());
        flag(one, "heading", node.isHeading());
        flag(one, "hidden", !node.isVisibleToUser());
        flag(one, "important", node.isImportantForAccessibility());
        for (AccessibilityNodeInfo.AccessibilityAction action : node.getActionList()) {
            int id = action.getId();
            if (id == AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_DOWN.getId()) one.put("down", true);
            if (id == AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_UP.getId()) one.put("up", true);
            if (id == AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_LEFT.getId()) one.put("left", true);
            if (id == AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_RIGHT.getId()) one.put("right", true);
            if (id == AccessibilityNodeInfo.ACTION_SCROLL_FORWARD) one.put("forward", true);
            if (id == AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD) one.put("backward", true);
        }
        nodes.put(one);
        for (int i = 0; i < node.getChildCount(); i++) {
            AccessibilityNodeInfo child = node.getChild(i);
            if (child != null) add(nodes, child, here);
        }
    }

    private static void put(JSONObject one, String name, CharSequence words) throws Exception {
        if (words != null && words.length() > 0) one.put(name, words.length() > 2000 ? words.subSequence(0, 2000).toString() : words.toString());
    }

    private static void flag(JSONObject one, String name, boolean is) throws Exception {
        if (is) one.put(name, true);
    }

    private static JSONArray bounds(Rect at) {
        return new JSONArray().put(at.left).put(at.top).put(at.right).put(at.bottom);
    }
}
