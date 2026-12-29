<script lang="ts">
// api and shit
import { voterLogin } from "./api";
import { auth } from "./auth.svelte";
import type { VoterPublic } from "./types";
import type { VoterLoginRequest } from "./types";

let nis = $state("");
let value = $state<DateValue>();
let submitting = $state(false);
let error = $state<string | null>(null);
let voter = $state<VoterPublic | null>(null);

// ui and shit
  import * as Card from "$lib/components/ui/card/index.js";
  import { Button } from "$lib/components/ui/button/index.js";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Label } from "$lib/components/ui/label/index.js";
  import { Badge } from "./components/ui/badge/index.js";
  import CalendarIcon from "@lucide/svelte/icons/calendar";
  import {
    type DateValue,
    DateFormatter,
    getLocalTimeZone,
  } from "@internationalized/date";
  import { cn } from "$lib/utils.js";
  import { Calendar } from "$lib/components/ui/calendar/index.js";
  import * as AlertDialog from "$lib/components/ui/alert-dialog/index.js";
    import { buttonVariants } from "$lib/components/ui/button/index.js";
  import * as Popover from "$lib/components/ui/popover/index.js";



  const df = new DateFormatter("en-US", {
    dateStyle: "long",
  });

  async function handleLogin(e: SubmitEvent) {
    e.preventDefault();
    if (!value) {
        error = "sigoblok piling tanggal lahir dulu lah";
        return;
    }    

    submitting = true;
    error = null;

    try {
        const res = await voterLogin({ nis, birthday: value.toString() });
        auth.setVoterToken(res.token);
        let voter = res.token;
    } catch (e) {
        error = e instanceof Error ? e.message : "login failed";
    } finally {
        submitting = false;
    }
  }


</script>

<Card.Root class="w-full max-w-sm">
  <Card.Header>
    <Card.Title>Login</Card.Title>
    <Card.Description
      >Enter your NIS and Birthday below to login to your account</Card.Description
    >
  </Card.Header>
  <Card.Content>
    <form id="voter-login-form" onsubmit={handleLogin}>
      <div class="flex flex-col gap-6">
        <div class="grid gap-2">
          <Label for="email">NIS</Label>
          <Input id="nis" type="text" inputmode="numeric" bind:value={nis} placeholder="e.g. 25260677" required />
        </div>
        <div class="grid gap-2">
          <Popover.Root>
            <Popover.Trigger>
              {#snippet child({ props })}
                <Button
                  variant="outline"
                  class={cn(
                    "w-[280px] justify-start text-start font-normal",
                    !value && "text-muted-foreground",
                  )}
                  {...props}
                >
                  <CalendarIcon class="me-2 size-4" />
                  {value
                    ? df.format(value.toDate(getLocalTimeZone()))
                    : "Select a date"}
                </Button>
              {/snippet}
            </Popover.Trigger>
            <Popover.Content class="w-auto p-0">
              <Calendar
                bind:value
                type="single"
                initialFocus
                captionLayout="dropdown"
              />
            </Popover.Content>
          </Popover.Root>
        </div>
      </div>
    </form>
  </Card.Content>
  <Card.Footer class="flex-col gap-2">
    <Button type="submit" class="w-full" form="voter-login-form" >Login</Button>
  </Card.Footer>
</Card.Root>


<AlertDialog.Root
open={error !== null}
onOpenChange={(open) => { if (!open) error = null; }}
>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>Error</AlertDialog.Title>
			<AlertDialog.Description>
				{error}
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Action onclick={() => (error = null)} >Continue</AlertDialog.Action>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>
