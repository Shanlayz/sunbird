use phoenix_runtime::Decoration;
use plugin_harness::{
   App,
   scenario,
};

fn tooltip(app: &App, server: u64) -> Vec<String> {
   app.decorations(Decoration::ServerTooltip, server)
      .iter()
      .map(|drawn| drawn.text())
      .collect()
}

scenario!(draws_who_is_online_and_how_many_members, |app| {
   let server = app.server().population(12_345, 678);
   let empty = app.server();

   assert_eq!(tooltip(app, server.id()), ["678 online", "12,345 members"]);
   assert_eq!(tooltip(app, empty.id()), ["0 online", "0 members"]);
});

scenario!(groups_digits_the_way_the_language_does, |app| {
   app.language("de");
   let server = app.server().population(12_345, 678);

   assert_eq!(tooltip(app, server.id()), ["678 online", "12.345 members"]);
});

scenario!(groups_digits_by_language_without_its_region, |app| {
   app.language("pt-BR");
   let server = app.server().population(12_345, 678);

   assert_eq!(tooltip(app, server.id()), ["678 online", "12.345 members"]);
});

scenario!(keeps_the_counts_it_read_for_five_minutes, |app| {
   let server = app.server().population(12_345, 678);
   assert_eq!(tooltip(app, server.id()), ["678 online", "12,345 members"]);

   let recounted = server.population(99_999, 999);

   assert_eq!(tooltip(app, recounted.id()), ["678 online", "12,345 members"]);
});
