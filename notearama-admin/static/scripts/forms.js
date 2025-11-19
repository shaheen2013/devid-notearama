const validFirstChar = (c) => {
  return /^[\.!@#$%&'\)\(\*\+,:;=><?\^]+$/.test(c);
}

const validLocal = (val) => {
  return /^[a-zA-Z0-9._-]+$/.test(val);
}

export const validateEmail = (userInput) => {

  if (userInput.length === 0) return "";

  // Indexes
  let i = 0;
  let charCount = 0;
  let atIdx;
  let periodIdx;

  // Booleans
  let hasAt = false;

  // Iterate until @ symbol if it exists
  for (; i < userInput.length; i++) {
    // Ensure a valid first character for the local portion.
    if (i === 0 && validFirstChar(userInput[i])) {
      return "The first character of the email address must not contain: '.!@#$%&')(*+,:;=><?^'";
    }

    // Ensure no period immediately precedes the @
    if (userInput[i] === '.') {
      if (userInput[i+1] === '@') {
        return "a '.' may not proceed an '@'";
      }
    }

    // Ensure there is no period immediately after the @
    if (userInput[i] === '@') {
      if (userInput[i+1] === '.') {
        return "a '.' may not follow an '@'";
      }
      hasAt = true;
      atIdx = i;
      i++;
      break;
    }

    charCount++;
  }

  // Check if @ is present.
  if (!hasAt) {
    if (!validLocal(userInput.slice(0, i))) {
      return "notearama requires that the local portion of email contains only: a-zA-Z0-9._-";
    }
    return "";
  }

  // If @ is present validate local portion of email
  if (!validLocal(userInput.slice(0, i-1))) { // Subtract 1 as to not include the @
    return "notearama requires that the local portion of email contains only: a-zA-Z0-9._-";
  }


  return "";
}

export const evalEmailSubmit = (userInput) => {
  if (userInput.length === 0) return false;

  // Indexes
  let i = 0;
  let charCount = 0;
  let atIdx;
  let periodIdx;

  // Booleans
  let hasAt = false;

  // Iterate until @ symbol if it exists
  for (; i < userInput.length; i++) {
    // Ensure a valid first character for the local portion.
    if (i === 0 && validFirstChar(userInput[i])) {
      return false;
    }

    // Ensure no period immediately precedes the @
    if (userInput[i] === '.') {
      if (userInput[i+1] === '@') {
        return false;
      }
    }

    // Ensure there is no period immediately after the @
    if (userInput[i] === '@') {
      if (userInput[i+1] === '.') {
        return false;
      }
      hasAt = true;
      atIdx = i;
      i++;
      break;
    }

    charCount++;
  }

  // Check if @ is present.
  if (!hasAt) {
    // If no @
    return false;
  }

  // Validate local portion of email
  if (!validLocal(userInput.slice(0, i-1))) { // Subtract 1 as to not include the @
    return false;
  }

  charCount = 0;

  for (; i < userInput.length; i++) {
    if (userInput[i] === '.') {
      periodIdx = i;
      i++;
      break;
    }
    charCount++;
  }

  if (periodIdx === undefined) {
    return false;
  } else {
    if (!userInput[i]) {
      return false;
    }
  }

  if (userInput.length > 320) return "Email address must be less than or equal to 320 characters in length";

  return true;
}

export const checkPasswordStrength = (password) => {
  let strength = 0;

  // Check for length
  if (password.length >= 12) {
    strength += 2;
  } else if (password.length >= 8) {
    strength += 1;
  }

  // Check for lowercase letters
  if (/[a-z]/.test(password)) {
    strength += 1;
  }

  // Check for uppercase letters
  if (/[A-Z]/.test(password)) {
    strength += 1;
  }

  // Check for numbers
  if (/\d/.test(password)) {
    strength += 1;
  }

  // Check for special characters
  if (/[^a-zA-Z0-9]/.test(password)) {
    strength += 1;
  }

  // Check for no dictionary words or repeated characters (optional)
  if (password.match(/(.)\1/)) {
    strength -= 1;  // Decrease strength for repeated characters
  }

  return strength;
}

export function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}

export const submitNew = async (body) => {
  const csrfToken = getCookie("seasurfarama");
  let res = await fetch("/signup", {
    method: "POST",
    headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
    body,
  });

  if (res.ok) {
    let body = await res.json();

    if (body.location) {
      window.location = body.location;
    }
  } else {
    if (contentType && contentType.includes('application/json')) {
      // If it's JSON, parse it
      let body = await res.json();
      console.log("BODY: ", body);
      document.getElementById('auth-err').textContent = body.error;
    } else if (contentType && contentType.includes('text/')) {
      window.location = "/errors/500";
    }
  }
}


export const submitNewAdmin = async (body) => {
  const csrfToken = getCookie("seasurfarama");
  let res = await fetch("/admins/create", {
    method: "POST",
    headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
    body,
  });

  if (res.ok) {
    let body = await res.json();

    if (body.location) {
      window.location = body.location;
    }
  } else {
    const contentType = res.headers.get('Content-Type');
    if (contentType && contentType.includes('application/json')) {
      // If it's JSON, parse it
      let body = await res.json();
      //console.log("BODY: ", body);
      return body;
    } else if (contentType && contentType.includes('text/')) {
      window.location = "/errors/500";
    } else {
      window.location = "/errors/500";
    }
  }
}