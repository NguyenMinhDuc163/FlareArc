use crate::i18n::locales::Entries;
pub const ENTRIES: Entries = &[
    (
        "onboarding.task.overview.find-service.choose.title",
        r###"Choose a task"###,
    ),
    (
        "onboarding.task.overview.find-service.choose.body",
        r###"Choose what you want to do. A guide opens at the real controls."###,
    ),
    (
        "onboarding.task.overview.find-service.task.title",
        r###"Start one task"###,
    ),
    (
        "onboarding.task.overview.find-service.task.body",
        r###"Select a task to open its guide. A custom domain is optional for many services."###,
    ),
    (
        "onboarding.task.account.switch.select.title",
        r###"Choose an account"###,
    ),
    (
        "onboarding.task.account.switch.select.body",
        r###"Select the account that owns your resources. Switching clears this account’s guide."###,
    ),
    (
        "onboarding.task.settings.guidance.preferences.title",
        r###"Your guidance preferences"###,
    ),
    (
        "onboarding.task.settings.guidance.preferences.body",
        r###"Turn tips on or off here. You can still start a guide yourself."###,
    ),
    (
        "onboarding.task.settings.guidance.reset.title",
        r###"Reset only guide progress"###,
    ),
    (
        "onboarding.task.settings.guidance.reset.body",
        r###"Use Reset only when you want a fresh start. Your resources and drafts stay intact."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.open.title",
        r###"Create a tunnel"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.open.body",
        r###"Select Create tunnel."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.name.title",
        r###"Name your tunnel"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.name.body",
        r###"Use a memorable name, such as home-server. Leave the field when ready."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.create.title",
        r###"Create your tunnel"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.create.body",
        r###"Select Create. Wait for Cloudflare to return the new tunnel."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.install.title",
        r###"Install the connector"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.install.body",
        r###"Choose your server OS and run the displayed command on that server. Keep its token private."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.connectors.title",
        r###"Check the connector"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.connectors.body",
        r###"Open Connectors to check this tunnel."###,
    ),
    (
        "onboarding.task.tunnels.first-connector.verify.title",
        r###"Refresh connection status"###,
    ),
    (
        "onboarding.task.tunnels.first-connector.verify.body",
        r###"Refresh after installation. Continue only when this tunnel has an active connector."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.select.title",
        r###"Choose a tunnel"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.select.body",
        r###"Open the tunnel you want to publish through."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.routes.title",
        r###"Open public routes"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.routes.body",
        r###"Select Published routes."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.add.title",
        r###"Add a public hostname"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.add.body",
        r###"Select Add route."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.host.title",
        r###"Choose the hostname"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.host.body",
        r###"Choose a visible zone and enter the subdomain you want."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.origin.title",
        r###"Set the app address"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.origin.body",
        r###"Enter the host and port reachable from cloudflared, such as localhost and 3000 on the same server."###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.save.title",
        r###"Save the route"###,
    ),
    (
        "onboarding.task.tunnels.published-hostname.save.body",
        r###"Review the hostname and origin, then save. DNS changes may need confirmation."###,
    ),
    (
        "onboarding.task.tunnels.private-route.open.title",
        r###"Add a private route"###,
    ),
    (
        "onboarding.task.tunnels.private-route.open.body",
        r###"Select Add route. No custom domain is needed."###,
    ),
    (
        "onboarding.task.tunnels.private-route.cidr.title",
        r###"Enter a network"###,
    ),
    (
        "onboarding.task.tunnels.private-route.cidr.body",
        r###"Use a CIDR such as 192.0.2.0/24 and choose the tunnel and virtual network."###,
    ),
    (
        "onboarding.task.tunnels.private-route.save.title",
        r###"Save the private route"###,
    ),
    (
        "onboarding.task.tunnels.private-route.save.body",
        r###"Review the network and save. Client enrollment and routing remain separate."###,
    ),
    (
        "onboarding.task.pages.first-site.open.title",
        r###"Import a project"###,
    ),
    (
        "onboarding.task.pages.first-site.open.body",
        r###"Select New project."###,
    ),
    (
        "onboarding.task.pages.first-site.repository.title",
        r###"Choose the repository"###,
    ),
    (
        "onboarding.task.pages.first-site.repository.body",
        r###"Enter the Git repository URL and branch you want to deploy."###,
    ),
    (
        "onboarding.task.pages.first-site.inspect.title",
        r###"Inspect the project"###,
    ),
    (
        "onboarding.task.pages.first-site.inspect.body",
        r###"Inspect the repository. If Git access is missing, authorize it on Cloudflare first."###,
    ),
    (
        "onboarding.task.pages.first-site.config.title",
        r###"Review the build settings"###,
    ),
    (
        "onboarding.task.pages.first-site.config.body",
        r###"Check framework, root, build command and output directory for this repository."###,
    ),
    (
        "onboarding.task.pages.first-site.preflight.title",
        r###"Review deployment"###,
    ),
    (
        "onboarding.task.pages.first-site.preflight.body",
        r###"Continue to preflight and review the real permissions and build plan."###,
    ),
    (
        "onboarding.task.pages.first-site.deploy.title",
        r###"Create the project"###,
    ),
    (
        "onboarding.task.pages.first-site.deploy.body",
        r###"Review the plan, then create and deploy. This does not guarantee production is ready yet."###,
    ),
    (
        "onboarding.task.pages.first-site.status.title",
        r###"Check the deployment"###,
    ),
    (
        "onboarding.task.pages.first-site.status.body",
        r###"Read the status, logs and production URL before opening your site."###,
    ),
    (
        "onboarding.task.pages.existing-project.select.title",
        r###"Open a project"###,
    ),
    (
        "onboarding.task.pages.existing-project.select.body",
        r###"Select the project you want to inspect."###,
    ),
    (
        "onboarding.task.pages.existing-project.deployments.title",
        r###"Open deployments"###,
    ),
    (
        "onboarding.task.pages.existing-project.deployments.body",
        r###"Select Deployments to inspect a real build."###,
    ),
    (
        "onboarding.task.pages.existing-project.logs.title",
        r###"Inspect the build"###,
    ),
    (
        "onboarding.task.pages.existing-project.logs.body",
        r###"Open a deployment’s logs. Retry or rollback only if you choose to, after reviewing the confirmation."###,
    ),
    (
        "onboarding.task.pages.custom-domain.select.title",
        r###"Open a project"###,
    ),
    (
        "onboarding.task.pages.custom-domain.select.body",
        r###"Choose the project that will serve this domain."###,
    ),
    (
        "onboarding.task.pages.custom-domain.domains.title",
        r###"Open Domains"###,
    ),
    (
        "onboarding.task.pages.custom-domain.domains.body",
        r###"Select Domains. pages.dev works without this optional setup."###,
    ),
    (
        "onboarding.task.pages.custom-domain.name.title",
        r###"Enter your domain"###,
    ),
    (
        "onboarding.task.pages.custom-domain.name.body",
        r###"Enter a hostname you control. Review any DNS or zone requirements shown here."###,
    ),
    (
        "onboarding.task.pages.custom-domain.save.title",
        r###"Add the domain"###,
    ),
    (
        "onboarding.task.pages.custom-domain.save.body",
        r###"Add the hostname and wait for its verification status. Pending is not active."###,
    ),
    (
        "onboarding.task.workers.first-api.open.title",
        r###"Create an API"###,
    ),
    (
        "onboarding.task.workers.first-api.open.body",
        r###"Select Create Worker."###,
    ),
    (
        "onboarding.task.workers.first-api.name.title",
        r###"Name the Worker"###,
    ),
    (
        "onboarding.task.workers.first-api.name.body",
        r###"Use a short name, such as my-api. The proposed URL is not live yet."###,
    ),
    (
        "onboarding.task.workers.first-api.template.title",
        r###"Choose a starting point"###,
    ),
    (
        "onboarding.task.workers.first-api.template.body",
        r###"Select a template for your API, then review its required resources."###,
    ),
    (
        "onboarding.task.workers.first-api.endpoint.title",
        r###"Choose public access"###,
    ),
    (
        "onboarding.task.workers.first-api.endpoint.body",
        r###"Keep workers.dev enabled for a public API. If the account address is missing, use Set up workers.dev below."###,
    ),
    (
        "onboarding.task.workers.first-api.deploy.title",
        r###"Deploy the API"###,
    ),
    (
        "onboarding.task.workers.first-api.deploy.body",
        r###"Review the configuration and select Deploy. Confirm exposure only when intended."###,
    ),
    (
        "onboarding.task.workers.first-api.verify.title",
        r###"Inspect the live endpoint"###,
    ),
    (
        "onboarding.task.workers.first-api.verify.body",
        r###"A live URL needs an active version and enabled endpoint. Test the app separately."###,
    ),
    (
        "onboarding.task.workers.bind-resource.select.title",
        r###"Choose a Worker"###,
    ),
    (
        "onboarding.task.workers.bind-resource.select.body",
        r###"Open the Worker you want to configure."###,
    ),
    (
        "onboarding.task.workers.bind-resource.bindings.title",
        r###"Open Bindings"###,
    ),
    (
        "onboarding.task.workers.bind-resource.bindings.body",
        r###"Select Bindings."###,
    ),
    (
        "onboarding.task.workers.bind-resource.add.title",
        r###"Choose a resource"###,
    ),
    (
        "onboarding.task.workers.bind-resource.add.body",
        r###"Add a binding, then choose its type, name and resource."###,
    ),
    (
        "onboarding.task.workers.bind-resource.configure.title",
        r###"Review the binding"###,
    ),
    (
        "onboarding.task.workers.bind-resource.configure.body",
        r###"Use a name your code expects. Resource access is checked again before saving."###,
    ),
    (
        "onboarding.task.workers.bind-resource.save.title",
        r###"Save the configuration"###,
    ),
    (
        "onboarding.task.workers.bind-resource.save.body",
        r###"Save a new version. Promote it separately if you want it active."###,
    ),
    (
        "onboarding.task.workers.edit-version.select.title",
        r###"Choose a Worker"###,
    ),
    (
        "onboarding.task.workers.edit-version.select.body",
        r###"Open the Worker you want to edit."###,
    ),
    (
        "onboarding.task.workers.edit-version.code.title",
        r###"Open the editor"###,
    ),
    (
        "onboarding.task.workers.edit-version.code.body",
        r###"Select Code. Your draft stays in this workspace."###,
    ),
    (
        "onboarding.task.workers.edit-version.edit.title",
        r###"Edit your code"###,
    ),
    (
        "onboarding.task.workers.edit-version.edit.body",
        r###"Edit or import your source yourself. The guide never reads or changes the editor."###,
    ),
    (
        "onboarding.task.workers.edit-version.save.title",
        r###"Save an inactive version"###,
    ),
    (
        "onboarding.task.workers.edit-version.save.body",
        r###"Select Save version. Saving does not send production traffic to it."###,
    ),
    (
        "onboarding.task.workers.edit-version.versions.title",
        r###"Review versions"###,
    ),
    (
        "onboarding.task.workers.edit-version.versions.body",
        r###"Open Deployments. Promote or roll back only after your own review."###,
    ),
    (
        "onboarding.task.workers.inspect.select.title",
        r###"Choose a Worker"###,
    ),
    (
        "onboarding.task.workers.inspect.select.body",
        r###"Open the Worker you want to inspect."###,
    ),
    (
        "onboarding.task.workers.inspect.playground.title",
        r###"Open HTTP Playground"###,
    ),
    (
        "onboarding.task.workers.inspect.playground.body",
        r###"Choose the request options here. Sending a request is your choice."###,
    ),
    (
        "onboarding.task.workers.inspect.request.title",
        r###"Send a request when ready"###,
    ),
    (
        "onboarding.task.workers.inspect.request.body",
        r###"Review method, URL and body before sending. Requests can change application data."###,
    ),
    (
        "onboarding.task.workers.inspect.logs.title",
        r###"Inspect logs"###,
    ),
    (
        "onboarding.task.workers.inspect.logs.body",
        r###"Open Logs, then start a session if you need live events. No events does not prove app health."###,
    ),
    (
        "onboarding.task.publish.first-service.zone.title",
        r###"Choose a zone"###,
    ),
    (
        "onboarding.task.publish.first-service.zone.body",
        r###"Choose the zone for this public hostname. Other account-level services do not need one."###,
    ),
    (
        "onboarding.task.publish.first-service.hostname.title",
        r###"Choose the hostname"###,
    ),
    (
        "onboarding.task.publish.first-service.hostname.body",
        r###"Enter the subdomain you want people to visit."###,
    ),
    (
        "onboarding.task.publish.first-service.origin.title",
        r###"Set the origin"###,
    ),
    (
        "onboarding.task.publish.first-service.origin.body",
        r###"Enter the host and port your connector can reach. Choose the protocol separately."###,
    ),
    (
        "onboarding.task.publish.first-service.access.title",
        r###"Choose access protection"###,
    ),
    (
        "onboarding.task.publish.first-service.access.body",
        r###"Enable Access if visitors must sign in. Review who is allowed before deploying."###,
    ),
    (
        "onboarding.task.publish.first-service.preflight.title",
        r###"Check the plan"###,
    ),
    (
        "onboarding.task.publish.first-service.preflight.body",
        r###"Run preflight and resolve only the requirements reported for this task."###,
    ),
    (
        "onboarding.task.publish.first-service.deploy.title",
        r###"Deploy the service"###,
    ),
    (
        "onboarding.task.publish.first-service.deploy.body",
        r###"Review and confirm. A partial result remains partial; do not repeat successful steps blindly."###,
    ),
    (
        "onboarding.task.publish.first-service.report.title",
        r###"Read the result"###,
    ),
    (
        "onboarding.task.publish.first-service.report.body",
        r###"Check each result, install the connector if needed, then diagnose reachability."###,
    ),
    (
        "onboarding.task.drive.first-file.bucket.title",
        r###"Choose a bucket"###,
    ),
    (
        "onboarding.task.drive.first-file.bucket.body",
        r###"Choose the bucket for this upload, or use Create bucket first."###,
    ),
    (
        "onboarding.task.drive.first-file.upload.title",
        r###"Upload a file"###,
    ),
    (
        "onboarding.task.drive.first-file.upload.body",
        r###"Choose a file. Wait for the confirmed upload result, not just 100% transferred."###,
    ),
    (
        "onboarding.task.drive.first-file.transfers.title",
        r###"Check the transfer"###,
    ),
    (
        "onboarding.task.drive.first-file.transfers.body",
        r###"Open Transfers to inspect the actual result."###,
    ),
    (
        "onboarding.task.drive.share-file.object.title",
        r###"Choose a file"###,
    ),
    (
        "onboarding.task.drive.share-file.object.body",
        r###"Open the file you want to share. The guide does not select a file for you."###,
    ),
    (
        "onboarding.task.drive.share-file.share.title",
        r###"Open Share"###,
    ),
    (
        "onboarding.task.drive.share-file.share.body",
        r###"Select Share for this file."###,
    ),
    (
        "onboarding.task.drive.share-file.expiry.title",
        r###"Choose an expiry"###,
    ),
    (
        "onboarding.task.drive.share-file.expiry.body",
        r###"Choose how long the link should work. Anyone with the link may access this object."###,
    ),
    (
        "onboarding.task.drive.share-file.create.title",
        r###"Create the link"###,
    ),
    (
        "onboarding.task.drive.share-file.create.body",
        r###"Create the link explicitly. Keep the resulting signed URL private."###,
    ),
    (
        "onboarding.task.drive.connect-app.bucket.title",
        r###"Choose a bucket"###,
    ),
    (
        "onboarding.task.drive.connect-app.bucket.body",
        r###"Select the bucket your application needs."###,
    ),
    (
        "onboarding.task.drive.connect-app.api.title",
        r###"Open API access"###,
    ),
    (
        "onboarding.task.drive.connect-app.api.body",
        r###"Open API Access for scoped application credentials."###,
    ),
    (
        "onboarding.task.drive.connect-app.scope.title",
        r###"Limit access"###,
    ),
    (
        "onboarding.task.drive.connect-app.scope.body",
        r###"Choose a name, permission and expiry. Grant write access only when your app needs it."###,
    ),
    (
        "onboarding.task.drive.connect-app.create.title",
        r###"Create credentials"###,
    ),
    (
        "onboarding.task.drive.connect-app.create.body",
        r###"Create only after review. Secrets are shown once; the guide never reads or copies them."###,
    ),
    (
        "onboarding.task.d1.first-query.create.title",
        r###"Create a database"###,
    ),
    (
        "onboarding.task.d1.first-query.create.body",
        r###"Select Create database, or skip these creation steps to use an existing database."###,
    ),
    (
        "onboarding.task.d1.first-query.name.title",
        r###"Name the database"###,
    ),
    (
        "onboarding.task.d1.first-query.name.body",
        r###"Use a short name such as app-data."###,
    ),
    (
        "onboarding.task.d1.first-query.save.title",
        r###"Create the database"###,
    ),
    (
        "onboarding.task.d1.first-query.save.body",
        r###"Select Create and wait for Cloudflare to confirm."###,
    ),
    (
        "onboarding.task.d1.first-query.select.title",
        r###"Open your database"###,
    ),
    (
        "onboarding.task.d1.first-query.select.body",
        r###"Select the database you want to query."###,
    ),
    (
        "onboarding.task.d1.first-query.sql.title",
        r###"Open SQL"###,
    ),
    (
        "onboarding.task.d1.first-query.sql.body",
        r###"Open SQL, then enter a query yourself. SELECT 1 is a small read-only starting point."###,
    ),
    (
        "onboarding.task.d1.first-query.run.title",
        r###"Run the query"###,
    ),
    (
        "onboarding.task.d1.first-query.run.body",
        r###"Review the query and select Run. The guide never executes SQL."###,
    ),
    (
        "onboarding.task.d1.first-query.result.title",
        r###"Read the result"###,
    ),
    (
        "onboarding.task.d1.first-query.result.body",
        r###"Inspect the returned rows or error. Query success does not mean a schema was created."###,
    ),
    (
        "onboarding.task.d1.connect-app.select.title",
        r###"Choose a database"###,
    ),
    (
        "onboarding.task.d1.connect-app.select.body",
        r###"Open the database your application will use."###,
    ),
    (
        "onboarding.task.d1.connect-app.connect.title",
        r###"Open Connect"###,
    ),
    (
        "onboarding.task.d1.connect-app.connect.body",
        r###"Select Connect."###,
    ),
    (
        "onboarding.task.d1.connect-app.method.title",
        r###"Choose the connection method"###,
    ),
    (
        "onboarding.task.d1.connect-app.method.body",
        r###"Use the supported binding, REST, Gateway or ORM instructions. D1 has no TCP host and port."###,
    ),
    (
        "onboarding.task.d1.connect-app.application.title",
        r###"Configure your application"###,
    ),
    (
        "onboarding.task.d1.connect-app.application.body",
        r###"Follow only your chosen method. Create credentials explicitly if that method requires them."###,
    ),
    (
        "onboarding.task.mail.first-route.zone.title",
        r###"Choose the mail zone"###,
    ),
    (
        "onboarding.task.mail.first-route.zone.body",
        r###"Choose the domain whose mail you want to route."###,
    ),
    (
        "onboarding.task.mail.first-route.routing.title",
        r###"Open Email Routing"###,
    ),
    (
        "onboarding.task.mail.first-route.routing.body",
        r###"Open Routing and review any DNS setup warning before enabling it."###,
    ),
    (
        "onboarding.task.mail.first-route.destination.title",
        r###"Add a destination"###,
    ),
    (
        "onboarding.task.mail.first-route.destination.body",
        r###"Enter an inbox you control. Add it, then complete the verification email yourself."###,
    ),
    (
        "onboarding.task.mail.first-route.verify.title",
        r###"Verify the inbox"###,
    ),
    (
        "onboarding.task.mail.first-route.verify.body",
        r###"Add the destination if needed and follow Cloudflare’s verification email. Return and refresh its status."###,
    ),
    (
        "onboarding.task.mail.first-route.rule.title",
        r###"Set the forwarding rule"###,
    ),
    (
        "onboarding.task.mail.first-route.rule.body",
        r###"Choose the custom address and a verified destination."###,
    ),
    (
        "onboarding.task.mail.first-route.save.title",
        r###"Save the route"###,
    ),
    (
        "onboarding.task.mail.first-route.save.body",
        r###"Save the rule, then confirm the real routing status. DNS changes require your review."###,
    ),
    (
        "onboarding.task.mail.first-send.sending.title",
        r###"Set up the sending identity"###,
    ),
    (
        "onboarding.task.mail.first-send.sending.body",
        r###"Open Sending and choose the domain you control."###,
    ),
    (
        "onboarding.task.mail.first-send.dns.title",
        r###"Verify the domain"###,
    ),
    (
        "onboarding.task.mail.first-send.dns.body",
        r###"Review the exact DNS records and verify them. Never overwrite existing mail records without review."###,
    ),
    (
        "onboarding.task.mail.first-send.compose.title",
        r###"Write with a verified sender"###,
    ),
    (
        "onboarding.task.mail.first-send.compose.body",
        r###"Use this composer after the sending identity is verified."###,
    ),
    (
        "onboarding.task.mail.first-send.message.title",
        r###"Write the message"###,
    ),
    (
        "onboarding.task.mail.first-send.message.body",
        r###"Choose the verified sender, recipient, subject and body yourself."###,
    ),
    (
        "onboarding.task.mail.first-send.send.title",
        r###"Send when ready"###,
    ),
    (
        "onboarding.task.mail.first-send.send.body",
        r###"Review and confirm sending. Accepted means the provider accepted it, not that it was delivered."###,
    ),
    (
        "onboarding.task.mail.connect-app.integrations.title",
        r###"Open integrations"###,
    ),
    (
        "onboarding.task.mail.connect-app.integrations.body",
        r###"Choose Integrations."###,
    ),
    (
        "onboarding.task.mail.connect-app.method.title",
        r###"Choose a supported method"###,
    ),
    (
        "onboarding.task.mail.connect-app.method.body",
        r###"Review API or SMTP support and choose the narrowest permission your app needs."###,
    ),
    (
        "onboarding.task.mail.connect-app.credentials.title",
        r###"Create credentials explicitly"###,
    ),
    (
        "onboarding.task.mail.connect-app.credentials.body",
        r###"If supported, create credentials after review and configure your external app. The guide never reads the secret."###,
    ),
    (
        "onboarding.task.access.first-app.open.title",
        r###"Create an Access app"###,
    ),
    (
        "onboarding.task.access.first-app.open.body",
        r###"Select Create application."###,
    ),
    (
        "onboarding.task.access.first-app.name.title",
        r###"Name the application"###,
    ),
    (
        "onboarding.task.access.first-app.name.body",
        r###"Use a name people will recognize when signing in."###,
    ),
    (
        "onboarding.task.access.first-app.hostname.title",
        r###"Set the protected hostname"###,
    ),
    (
        "onboarding.task.access.first-app.hostname.body",
        r###"Enter the hostname and optional path this app should protect."###,
    ),
    (
        "onboarding.task.access.first-app.policy.title",
        r###"Choose access rules"###,
    ),
    (
        "onboarding.task.access.first-app.policy.body",
        r###"Set the session duration and an appropriate policy before saving."###,
    ),
    (
        "onboarding.task.access.first-app.save.title",
        r###"Save the application"###,
    ),
    (
        "onboarding.task.access.first-app.save.body",
        r###"Review the app and save. Verify policy and real traffic separately."###,
    ),
    (
        "onboarding.task.access.first-policy.open.title",
        r###"Create a policy"###,
    ),
    (
        "onboarding.task.access.first-policy.open.body",
        r###"Select Create policy."###,
    ),
    (
        "onboarding.task.access.first-policy.name.title",
        r###"Name the policy"###,
    ),
    (
        "onboarding.task.access.first-policy.name.body",
        r###"Use a name that describes who should get access."###,
    ),
    (
        "onboarding.task.access.first-policy.decision.title",
        r###"Choose the action"###,
    ),
    (
        "onboarding.task.access.first-policy.decision.body",
        r###"Choose Allow or the action your policy needs. Bypass removes Access checks; review it carefully."###,
    ),
    (
        "onboarding.task.access.first-policy.selectors.title",
        r###"Choose the identities"###,
    ),
    (
        "onboarding.task.access.first-policy.selectors.body",
        r###"Set Include, Exclude and Require selectors. Avoid rules broader than intended."###,
    ),
    (
        "onboarding.task.access.first-policy.save.title",
        r###"Save the policy"###,
    ),
    (
        "onboarding.task.access.first-policy.save.body",
        r###"Review the complete rule and save. Shared policies can affect multiple applications."###,
    ),
    (
        "onboarding.task.dns.first-record.zone.title",
        r###"Choose a zone"###,
    ),
    (
        "onboarding.task.dns.first-record.zone.body",
        r###"Select the domain whose DNS you want to change."###,
    ),
    (
        "onboarding.task.dns.first-record.open.title",
        r###"Add a DNS record"###,
    ),
    (
        "onboarding.task.dns.first-record.open.body",
        r###"Select Add record."###,
    ),
    (
        "onboarding.task.dns.first-record.type.title",
        r###"Choose the record type"###,
    ),
    (
        "onboarding.task.dns.first-record.type.body",
        r###"Choose the type your service requires."###,
    ),
    (
        "onboarding.task.dns.first-record.name.title",
        r###"Enter the record name"###,
    ),
    (
        "onboarding.task.dns.first-record.name.body",
        r###"Use @ for the root or a label such as app."###,
    ),
    (
        "onboarding.task.dns.first-record.content.title",
        r###"Enter its value"###,
    ),
    (
        "onboarding.task.dns.first-record.content.body",
        r###"Enter the address or target expected for this record type."###,
    ),
    (
        "onboarding.task.dns.first-record.options.title",
        r###"Review proxy and TTL"###,
    ),
    (
        "onboarding.task.dns.first-record.options.body",
        r###"Use proxy only for compatible services. Review the TTL before saving."###,
    ),
    (
        "onboarding.task.dns.first-record.save.title",
        r###"Save the record"###,
    ),
    (
        "onboarding.task.dns.first-record.save.body",
        r###"Save and wait for the API result. DNS propagation is a separate process."###,
    ),
    (
        "onboarding.task.rules.first-redirect.zone.title",
        r###"Choose a zone"###,
    ),
    (
        "onboarding.task.rules.first-redirect.zone.body",
        r###"Select the domain that will receive the request."###,
    ),
    (
        "onboarding.task.rules.first-redirect.open.title",
        r###"Add a redirect"###,
    ),
    (
        "onboarding.task.rules.first-redirect.open.body",
        r###"Select Add redirect."###,
    ),
    (
        "onboarding.task.rules.first-redirect.name.title",
        r###"Name the redirect"###,
    ),
    (
        "onboarding.task.rules.first-redirect.name.body",
        r###"Choose a short name for this rule."###,
    ),
    (
        "onboarding.task.rules.first-redirect.match.title",
        r###"Match the requests"###,
    ),
    (
        "onboarding.task.rules.first-redirect.match.body",
        r###"Set the matching host/path and review the preview."###,
    ),
    (
        "onboarding.task.rules.first-redirect.destination.title",
        r###"Set the destination"###,
    ),
    (
        "onboarding.task.rules.first-redirect.destination.body",
        r###"Enter the destination and review status code and query preservation. Avoid redirect loops."###,
    ),
    (
        "onboarding.task.rules.first-redirect.save.title",
        r###"Save the redirect"###,
    ),
    (
        "onboarding.task.rules.first-redirect.save.body",
        r###"Review and save the rule explicitly."###,
    ),
    (
        "onboarding.task.remote.first-device.open.title",
        r###"Connect a device"###,
    ),
    (
        "onboarding.task.remote.first-device.open.body",
        r###"Select Add device."###,
    ),
    (
        "onboarding.task.remote.first-device.name.title",
        r###"Name the device"###,
    ),
    (
        "onboarding.task.remote.first-device.name.body",
        r###"Use a name you will recognize later."###,
    ),
    (
        "onboarding.task.remote.first-device.method.title",
        r###"Choose how to connect"###,
    ),
    (
        "onboarding.task.remote.first-device.method.body",
        r###"Choose OS, browser or native methods, host and allowed identities. Each method has different requirements."###,
    ),
    (
        "onboarding.task.remote.first-device.preview.title",
        r###"Review the plan"###,
    ),
    (
        "onboarding.task.remote.first-device.preview.body",
        r###"Preview the real plan and resolve only its reported blockers."###,
    ),
    (
        "onboarding.task.remote.first-device.deploy.title",
        r###"Deploy after review"###,
    ),
    (
        "onboarding.task.remote.first-device.deploy.body",
        r###"Review each change and any Gateway consent before confirming."###,
    ),
    (
        "onboarding.task.remote.first-device.instructions.title",
        r###"Finish on the device"###,
    ),
    (
        "onboarding.task.remote.first-device.instructions.body",
        r###"Follow the connector and client instructions for the chosen method. Deployment alone does not prove connectivity."###,
    ),
    (
        "onboarding.task.ssh.first-session.target.title",
        r###"Choose an allowed server"###,
    ),
    (
        "onboarding.task.ssh.first-session.target.body",
        r###"Select a target configured by the FlareArc administrator."###,
    ),
    (
        "onboarding.task.ssh.first-session.auth.title",
        r###"Enter your login details"###,
    ),
    (
        "onboarding.task.ssh.first-session.auth.body",
        r###"Enter username and your chosen authentication method. The guide never reads credentials."###,
    ),
    (
        "onboarding.task.ssh.first-session.connect.title",
        r###"Connect to the server"###,
    ),
    (
        "onboarding.task.ssh.first-session.connect.body",
        r###"Connect and verify the host key in the real confirmation. No commands are sent by this guide."###,
    ),
    (
        "onboarding.task.ssh.first-session.terminal.title",
        r###"Your session is ready"###,
    ),
    (
        "onboarding.task.ssh.first-session.terminal.body",
        r###"Use the terminal yourself. Close the session normally when finished."###,
    ),
    (
        "onboarding.task.mcp.first-client.integrations.title",
        r###"Choose your MCP client"###,
    ),
    (
        "onboarding.task.mcp.first-client.integrations.body",
        r###"Open Integrations and select your supported client."###,
    ),
    (
        "onboarding.task.mcp.first-client.config.title",
        r###"Configure the client"###,
    ),
    (
        "onboarding.task.mcp.first-client.config.body",
        r###"Use the real configuration shown here. Copying it does not connect the client."###,
    ),
    (
        "onboarding.task.mcp.first-client.authorize.title",
        r###"Authorize from your client"###,
    ),
    (
        "onboarding.task.mcp.first-client.authorize.body",
        r###"Start the client’s OAuth flow. Review the account, zones and permissions before approving on Cloudflare/FlareArc."###,
    ),
    (
        "onboarding.task.mcp.first-client.agents.title",
        r###"Check active grants"###,
    ),
    (
        "onboarding.task.mcp.first-client.agents.body",
        r###"Open Agents and refresh to inspect the actual grant."###,
    ),
    (
        "onboarding.task.mcp.first-client.verify.title",
        r###"Refresh the grant"###,
    ),
    (
        "onboarding.task.mcp.first-client.verify.body",
        r###"Refresh after authorizing. Only a real active grant confirms the connection."###,
    ),
    (
        "onboarding.task.mcp.approval-guide.approvals.title",
        r###"Open pending approvals"###,
    ),
    (
        "onboarding.task.mcp.approval-guide.approvals.body",
        r###"Open Approvals. If none exist, there is nothing to approve."###,
    ),
    (
        "onboarding.task.mcp.approval-guide.inspect.title",
        r###"Inspect the actual plan"###,
    ),
    (
        "onboarding.task.mcp.approval-guide.inspect.body",
        r###"Choose a real pending plan and review every action and effect. The guide never approves it."###,
    ),
    (
        "onboarding.task.mcp.approval-guide.activity.title",
        r###"Review execution separately"###,
    ),
    (
        "onboarding.task.mcp.approval-guide.activity.body",
        r###"Open Activity to inspect results. Approval alone does not mean the client applied the plan."###,
    ),
    (
        "onboarding.task.tunnels.private-route.open-open.title",
        r###"Open Private Routes"###,
    ),
    (
        "onboarding.task.tunnels.private-route.open-open.body",
        r###"Select Private Routes. This does not require a custom domain."###,
    ),
    (
        "onboarding.task.pages.custom-domain.open-domains.title",
        r###"Open Settings"###,
    ),
    (
        "onboarding.task.pages.custom-domain.open-domains.body",
        r###"Select Settings, then Domains."###,
    ),
    (
        "onboarding.task.pages.first-site.open-status.title",
        r###"Open the project overview"###,
    ),
    (
        "onboarding.task.pages.first-site.open-status.body",
        r###"Select Overview to inspect status and the production URL."###,
    ),
    (
        "onboarding.task.setup.workers-address.open.title",
        r###"Choose your Workers address"###,
    ),
    (
        "onboarding.task.setup.workers-address.open.body",
        r###"Select Set up workers.dev. Your source and bindings stay in the draft."###,
    ),
    (
        "onboarding.task.setup.workers-address.name.title",
        r###"Name the account address"###,
    ),
    (
        "onboarding.task.setup.workers-address.name.body",
        r###"Choose a short name, such as my-workspace. The example URL is not live yet."###,
    ),
    (
        "onboarding.task.setup.workers-address.review.title",
        r###"Review public exposure"###,
    ),
    (
        "onboarding.task.setup.workers-address.review.body",
        r###"Continue to the real confirmation and review the public address."###,
    ),
    (
        "onboarding.task.setup.workers-address.confirm.title",
        r###"Confirm the address"###,
    ),
    (
        "onboarding.task.setup.workers-address.confirm.body",
        r###"Confirm only if you want this account address. An existing address is never renamed here."###,
    ),
    (
        "onboarding.task.setup.r2-storage.open.title",
        r###"Check R2 storage setup"###,
    ),
    (
        "onboarding.task.setup.r2-storage.open.body",
        r###"Open this requirement. Only an explicit inactive response needs activation."###,
    ),
    (
        "onboarding.task.setup.r2-storage.dashboard.title",
        r###"Activate on Cloudflare"###,
    ),
    (
        "onboarding.task.setup.r2-storage.dashboard.body",
        r###"Open Cloudflare and review the R2 subscription, usage and payment details before activating. Return here afterward."###,
    ),
    (
        "onboarding.task.setup.r2-storage.verify.title",
        r###"Check again"###,
    ),
    (
        "onboarding.task.setup.r2-storage.verify.body",
        r###"Check again after activation. A successful empty bucket list is valid; permissions remain separate."###,
    ),
    (
        "onboarding.task.setup.r2-grant.open.title",
        r###"Review transfer authorization"###,
    ),
    (
        "onboarding.task.setup.r2-grant.open.body",
        r###"Open the requirement for Account API Tokens Write. Other product permissions stay separate."###,
    ),
    (
        "onboarding.task.setup.r2-grant.authorize.title",
        r###"Authorize only when needed"###,
    ),
    (
        "onboarding.task.setup.r2-grant.authorize.body",
        r###"Use the existing consent flow. Review Account API Tokens Write under Sensitive scopes; cancel if you do not need transfers."###,
    ),
    (
        "onboarding.task.setup.r2-grant.verify.title",
        r###"Check the granted permission"###,
    ),
    (
        "onboarding.task.setup.r2-grant.verify.body",
        r###"After returning, check the actual grant. Consent does not guarantee account-role permissions."###,
    ),
    (
        "onboarding.task.setup.domain.open.title",
        r###"Check the required zone"###,
    ),
    (
        "onboarding.task.setup.domain.open.body",
        r###"Open this requirement. No visible zones is different from a permission error."###,
    ),
    (
        "onboarding.task.setup.domain.dashboard.title",
        r###"Finish domain setup"###,
    ),
    (
        "onboarding.task.setup.domain.dashboard.body",
        r###"Open Cloudflare for a domain you control. Review its DNS and assigned nameservers. Return after verification; no purchase is required by this guide."###,
    ),
    (
        "onboarding.task.setup.domain.verify.title",
        r###"Refresh zone status"###,
    ),
    (
        "onboarding.task.setup.domain.verify.body",
        r###"Check again. Pending is not active; choose the correct zone before using production proxy traffic."###,
    ),
    (
        "onboarding.task.setup.zero-trust.open.title",
        r###"Check this Access requirement"###,
    ),
    (
        "onboarding.task.setup.zero-trust.open.body",
        r###"Open the requirement only for a task that needs Zero Trust."###,
    ),
    (
        "onboarding.task.setup.zero-trust.dashboard.title",
        r###"Set up on Cloudflare"###,
    ),
    (
        "onboarding.task.setup.zero-trust.dashboard.body",
        r###"If absence is confirmed, open Zero Trust, choose a team name and review the plan/payment step. Return afterward."###,
    ),
    (
        "onboarding.task.setup.zero-trust.verify.title",
        r###"Verify the organization"###,
    ),
    (
        "onboarding.task.setup.zero-trust.verify.body",
        r###"Check again. App and policy access still require their own permissions; unknown is not inactive."###,
    ),
    (
        "onboarding.task.setup.r2-cors.open.title",
        r###"Open bucket Storage"###,
    ),
    (
        "onboarding.task.setup.r2-cors.open.body",
        r###"Open Storage for the selected bucket and review the exact application origin."###,
    ),
    (
        "onboarding.task.setup.r2-cors.enable.title",
        r###"Enable direct transfers"###,
    ),
    (
        "onboarding.task.setup.r2-cors.enable.body",
        r###"Enable CORS only for this bucket and origin. Existing rules are preserved and read back after saving."###,
    ),
    (
        "onboarding.task.setup.pages-git.authorize.title",
        r###"Authorize GitHub to access your repositories"###,
    ),
    (
        "onboarding.task.setup.pages-git.authorize.body",
        r###"Open Cloudflare Dashboard → Workers & Pages. Click "+ Create application" → "From Git repository" → "Continue with GitHub". Complete the GitHub authorization when prompted. Return here and click Retry — your form settings are saved."###,
    ),
    (
        "onboarding.task.setup.r2-bucket.open.title",
        r###"Create your first bucket"###,
    ),
    (
        "onboarding.task.setup.r2-bucket.open.body",
        r###"Select Create bucket. An empty list does not mean R2 is inactive."###,
    ),
    (
        "onboarding.task.setup.r2-bucket.name.title",
        r###"Name the bucket"###,
    ),
    (
        "onboarding.task.setup.r2-bucket.name.body",
        r###"Choose a unique bucket name. Leave managed Drive off if you only need an ordinary bucket."###,
    ),
    (
        "onboarding.task.setup.r2-bucket.create.title",
        r###"Create after review"###,
    ),
    (
        "onboarding.task.setup.r2-bucket.create.body",
        r###"Review the bucket type and confirm creation. No resource is created by the guide."###,
    ),
    (
        "onboarding.task.setup.domain-hostname.dashboard.title",
        r###"Add the matching domain"###,
    ),
    (
        "onboarding.task.setup.domain-hostname.dashboard.body",
        r###"Open Cloudflare for a domain you control and complete DNS/nameserver verification. Return here to check this hostname."###,
    ),
    (
        "onboarding.task.setup.domain-hostname.verify.title",
        r###"Check the hostname again"###,
    ),
    (
        "onboarding.task.setup.domain-hostname.verify.body",
        r###"Check again after verification. The selected zone must cover this hostname and be active."###,
    ),
    ("onboarding.show_me", r###"Guide"###),
    ("onboarding.reference", r###"Help & documentation"###),
    (
        "onboarding.choose_task",
        r###"What would you like to do?"###,
    ),
    ("onboarding.more_tasks", r###"More tasks"###),
    ("onboarding.your_tasks", r###"Your tasks"###),
    (
        "onboarding.guide_viewed",
        r###"Guide viewed · verify the real result separately"###,
    ),
    ("onboarding.guide_progress", r###"Guide progress"###),
    ("onboarding.done", r###"Done"###),
    ("onboarding.not_started", r###"Ready when you are"###),
    ("onboarding.manuals", r###"Manual setup & reference"###),
    (
        "onboarding.use_selection",
        r###"Continue with this choice"###,
    ),
    (
        "onboarding.wait_result",
        r###"Waiting for the real result…"###,
    ),
    (
        "onboarding.act_here",
        r###"Fill in the field above to continue."###,
    ),
    (
        "onboarding.open_needed",
        r###"Open this view to continue"###,
    ),
    (
        "onboarding.open_hint",
        r###"Click the highlighted button to open the panel. Your work stays here."###,
    ),
    (
        "onboarding.target_unavailable",
        r###"This control is not available here yet. Retry, skip this instruction, or open the reference."###,
    ),
    ("onboarding.retry_target", r###"Find the control again"###),
    ("onboarding.guide_setup", r###"Guide me"###),
    (
        "onboarding.setup_needed",
        r###"This task needs one more setup step. Your current work stays here."###,
    ),
    ("onboarding.details", r###"Details"###),
    (
        "onboarding.task.drive.first-file.storage.title",
        r###"Check this bucket’s transfers"###,
    ),
    (
        "onboarding.task.drive.first-file.storage.body",
        r###"Open Storage to read this bucket’s CORS configuration. No credential is created by this check."###,
    ),
    (
        "onboarding.task.drive.first-file.cors.title",
        r###"Use this application origin"###,
    ),
    (
        "onboarding.task.drive.first-file.cors.body",
        r###"If CORS is missing, choose Guide me. Unknown CORS does not mean R2 is inactive."###,
    ),
    (
        "onboarding.task.drive.first-file.files.title",
        r###"Return to files"###,
    ),
    (
        "onboarding.task.drive.first-file.files.body",
        r###"Open All files. Your selected bucket stays the same."###,
    ),
    (
        "onboarding.task.pages.custom-domain.verify.title",
        r###"Verify domain status"###,
    ),
    (
        "onboarding.task.pages.custom-domain.verify.body",
        r###"Check the returned status after refreshing. Pending verification is not an active custom domain."###,
    ),
];
