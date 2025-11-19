

export const signOutFunc = async () => {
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