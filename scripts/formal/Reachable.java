// Finite safety check for Freshness.tla only. TLC evaluates the states,
// transitions and invariant. The queue below gives a shortest failing trace.
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import tlc2.tool.TLCState;
import tlc2.tool.impl.FastTool;

public final class Reachable {
    record Visit(TLCState state, int parent, String action) {}
    private final ArrayList<Visit> queue = new ArrayList<>();
    private final HashMap<String, Integer> ids = new HashMap<>();

    int visit(TLCState state, int parent, String action) {
        // This model has just a string phase and a Boolean changed flag.
        String key = state.toString();
        if (ids.containsKey(key)) return ids.get(key);
        int id = queue.size();
        if (id >= 32) throw new IllegalStateException("review the model bounds");
        queue.add(new Visit(state, parent, action));
        ids.put(key, id);
        return id;
    }

    void run(String config, Path diagram) throws Exception {
        var tool = new FastTool("Freshness", config);
        var init = tool.getInitStates();
        if (init.size() != 1 || tool.getInvariants().length != 1
                || !tool.getInvNames()[0].equals("NoStalePass")) {
            throw new IllegalStateException("expected one initial state and NoStalePass");
        }
        visit(init.elementAt(0), -1, "Init");
        var chart = new StringBuilder("flowchart LR\n");
        int firstBad = -1, violations = 0, edges = 0;
        for (int i = 0; i < queue.size(); i++) {
            var state = queue.get(i).state();
            String phase = state.lookup("phase").toString().replace("\"", "");
            String suffix = state.lookup("changed").toString().equals("TRUE") ? " · edited" : "";
            chart.append("  s" + i + "[\"" + phase + suffix + "\"]\n");
            if (!tool.isValid(tool.getInvariants()[0], state)) {
                if (firstBad < 0) firstBad = i;
                violations++;
                chart.append("  style s" + i + " fill:#ffe7e5,stroke:#bd241b,color:#722220\n");
            }
            int before = edges;
            for (var action : tool.getActions()) {
                var next = tool.getNextStates(action, state);
                for (int j = 0; j < next.size(); j++) {
                    String name = action.getName().toString();
                    int to = visit(next.elementAt(j), i, name);
                    edges++;
                    if (i != to) chart.append("  s" + i + " -->|" + name + "| s" + to + "\n");
                }
            }
            if (edges == before) throw new IllegalStateException("deadlock at " + state);
        }
        if (firstBad >= 0) {
            var path = new ArrayList<String>();
            for (int i = firstBad; i >= 0; i = queue.get(i).parent()) {
                path.add(0, queue.get(i).action());
                chart.append("  style s" + i + " stroke:#bd241b,stroke-width:3px\n");
            }
            System.out.println("TRACE " + String.join(" ", path));
        }
        Files.writeString(diagram, chart);
        System.out.printf("NoStalePass states=%d transitions=%d violations=%d%n",
                          queue.size(), edges, violations);
        if (violations > 0) System.exit(1);
    }

    public static void main(String[] args) throws Exception {
        new Reachable().run(args[0], Path.of(args[1]));
    }
}
