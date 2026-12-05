use crate::i18n::locales::Entries;
pub const ENTRIES: Entries = &[
    ("mcp.title","MCP Server"),("mcp.subtitle","Connect AI agents to your infrastructure"),("mcp.disabled","MCP is disabled by the operator. Set MCP_ENABLED=true and restart FlareArc to accept connections."),
    ("mcp.tab.overview","Overview"),("mcp.tab.integrations","Integrations"),("mcp.tab.agents","Agents"),("mcp.tab.approvals","Approvals"),("mcp.tab.tools","Tools"),("mcp.tab.activity","Activity"),
    ("mcp.endpoint","Server endpoint"),("mcp.copy_endpoint","Copy endpoint"),("mcp.status.available","Available"),("mcp.status.disabled","Disabled"),("mcp.connect","Connect an agent"),
    ("mcp.overview.body","OAuth keeps Cloudflare credentials inside FlareArc. Each agent receives only the account, zones and tool groups you approve."),
    ("mcp.integrations.title","Choose your MCP client"),("mcp.integrations.body","Copy a command or configuration, then complete sign-in in your browser."),("mcp.setup","Setup"),("mcp.command","Command"),("mcp.config","Configuration"),("mcp.auth_note","The client opens FlareArc for OAuth sign-in. Do not paste Cloudflare tokens into the client."),
    ("mcp.agents.title","Authorized agents"),("mcp.agents.empty","No agent grants yet. Add a client to create the first grant."),("mcp.revoke","Revoke agent"),("mcp.revoked","Agent grant revoked."),("mcp.read_only","Read only"),("mcp.approval","Approval required"),
    ("mcp.approvals.title","Mutation approvals"),("mcp.approvals.empty","No plans are waiting for review."),("mcp.approve","Approve plan"),("mcp.deny","Deny plan"),("mcp.plan_decided","Plan decision saved."),("mcp.destructive","Destructive"),
    ("mcp.tools.title","Effective tool catalog"),("mcp.tools.body","The server lists only tools allowed by the grant. Apply tools also enforce account, zone and approval checks."),("mcp.read","Read"),("mcp.mutation","Mutation"),
    ("mcp.activity.title","Recent activity"),("mcp.activity.body","Grant activity is kept in RAM and cleared when FlareArc restarts."),("mcp.activity.empty","No activity has been recorded for this browser session."),
    ("mcp.prompt.title","Example prompts"),("mcp.prompt.one","List my tunnels and explain which connectors are offline."),("mcp.prompt.two","Preview a protected deployment for api.example.com. Do not apply it."),("mcp.prompt.three","Diagnose the Remote Access device named home-pc and suggest the next safe step."),
    ("mcp.consent.authorize","Authorize"),("mcp.consent.body","Choose the exact Cloudflare scope this agent may use."),("mcp.consent.account","Cloudflare account"),("mcp.consent.zones","Zone IDs"),("mcp.consent.zones_hint","Comma-separated IDs, or * for all account zones"),("mcp.consent.mode","Execution mode"),("mcp.consent.read_only","Read only"),("mcp.consent.approval","Approval required"),("mcp.consent.lifetime","Grant lifetime"),("mcp.consent.hour","1 hour"),("mcp.consent.hours8","8 hours"),("mcp.consent.hours24","24 hours"),("mcp.consent.groups","Tool groups"),("mcp.consent.view","View infrastructure"),("mcp.consent.diagnose","Diagnose"),("mcp.consent.deploy","Deploy services"),("mcp.consent.remote","Remote devices"),("mcp.consent.tunnels","Manage tunnels and networks"),("mcp.consent.dns","Manage DNS and redirects"),("mcp.consent.access","Manage Access"),("mcp.consent.delete","Delete resources"),("mcp.consent.allow","Authorize agent"),("mcp.consent.deny","Deny request"),
    ("mcp.consent.workers","Read Workers metadata"),
    ("mcp.consent.pages","Read Pages metadata"),
    ("mcp.consent.r2","Read R2 bucket metadata"),
    ("mcp.consent.d1","Read D1 metadata and schema"),
    ("mcp.consent.mail","Read Mail configuration"),
];
