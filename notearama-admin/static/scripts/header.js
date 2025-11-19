const signOutFunc = async () => {
  const res = await fetch("/signout", {
    method: "POST",
  });

  if (res.ok) {
    const body = await res.json();

    if (body.location) {
      window.location = body.location;
    }
  } else {
    const err = res.json();
  }
}


// Ensure that the DOM has been loaded.

window.addEventListener('load', () => {
  const signOut = document.getElementById("sign-out");

  if (signOut !== null) {
    signOut.addEventListener("click", signOutFunc);
  }
});